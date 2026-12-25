//! The Java grammar, as a hand-written recursive-descent parser.
//!
//! Each function parses one construct and wraps it in a node. Functions that
//! loop must consume at least one token per iteration; where a sub-parser
//! might not, the loop checks for progress and skips a token itself.

mod exprs;
mod stmts;
mod types;

use crate::SyntaxKind::{self, *};
use crate::parser::{Body, CompletedMarker, Marker, Parser};

/// How far into a compilation unit the parser is: its parts come in order.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Section {
    Package,
    Imports,
    Declarations,
}

pub(crate) fn compilation_unit(p: &mut Parser<'_>) {
    let m = p.start();
    let mut section = Section::Package;
    let mut has_package = false;
    while !p.at_end() {
        let before = p.pos();
        top_level_item(p, &mut section, &mut has_package);
        if p.pos() == before {
            p.err_and_bump(EXPECTED_TOP_LEVEL);
        }
    }
    m.complete(p, COMPILATION_UNIT);
}

const EXPECTED_TOP_LEVEL: &str = "expected a class, interface, enum, or record";

fn top_level_item(p: &mut Parser<'_>, section: &mut Section, has_package: &mut bool) {
    match p.current() {
        SEMI => {
            // Only what is left of an empty declaration, which can follow a
            // type but not come between imports.
            if *section < Section::Declarations && next_item_is_import(p) {
                p.error("extraneous `;` before an import");
            }
            let m = p.start();
            p.bump();
            m.complete(p, EMPTY_DECL);
        }
        IMPORT_KW => {
            if *section == Section::Declarations {
                p.error("imports must come before the first declaration");
            }
            if *section == Section::Package {
                *section = Section::Imports;
            }
            let m = p.start();
            p.bump();
            // `import module java.base;`, while `import module.Name;` names
            // a type in a package called `module`.
            let kind = if p.at_word("module") && p.nth(1) == IDENT {
                p.bump();
                name(p);
                MODULE_IMPORT_DECL
            } else {
                p.eat(STATIC_KW);
                let start = p.pos();
                name(p);
                if p.at(DOT) && p.nth(1) == STAR {
                    p.bump();
                    p.bump();
                } else if p.pos() == start + 1 {
                    p.expect(DOT);
                }
                IMPORT_DECL
            };
            p.expect(SEMI);
            m.complete(p, kind);
        }
        _ => {
            let m = p.start();
            let has_modifiers = modifiers(p, true);
            if p.at(PACKAGE_KW) {
                if *section != Section::Package {
                    p.error("the package declaration must come first");
                }
                *section = Section::Imports;
                *has_package = true;
                if p.kind_at(p.pos().wrapping_sub(1)).is_modifier_keyword() {
                    p.error("a package declaration can only have annotations");
                }
                p.bump();
                name(p);
                p.expect(SEMI);
                m.complete(p, PACKAGE_DECL);
                return;
            }
            *section = Section::Declarations;
            if at_module_decl(p) {
                module_decl(p, m);
            } else if at_type_decl(p) {
                type_decl(p, m);
            } else if at_compact_member(p) {
                // A compact source file: the members of a class that is not
                // written down.
                if *has_package {
                    p.error("a file with a package cannot have fields or methods outside a class");
                }
                field_or_method(p, m, true);
            } else {
                p.error(EXPECTED_TOP_LEVEL);
                if has_modifiers {
                    m.complete(p, ERROR);
                } else {
                    m.abandon(p);
                }
            }
        }
    }
}

/// At a `;`: whether an import is what comes after it and any others.
fn next_item_is_import(p: &Parser<'_>) -> bool {
    let mut i = p.pos();
    while p.kind_at(i) == SEMI {
        i += 1;
    }
    p.kind_at(i) == IMPORT_KW
}

/// Whether a field or a method starts here, outside of any class. Looks for
/// the name after the type, so that a stray word is not taken for a type.
fn at_compact_member(p: &Parser<'_>) -> bool {
    if p.at(LT) || p.at(VOID_KW) {
        return p.at(LT) || p.nth(1) == IDENT;
    }
    types::la_type(p, p.pos()).is_some_and(|end| {
        p.kind_at(end) == IDENT
            && matches!(
                p.kind_at(end + 1),
                L_PAREN | EQ | SEMI | COMMA | L_BRACK | AT
            )
    })
}

fn at_module_decl(p: &Parser<'_>) -> bool {
    let i = if p.at_word("open") {
        p.pos() + 1
    } else {
        p.pos()
    };
    p.is_word_at(i, "module") && p.kind_at(i + 1) == IDENT
}

fn module_decl(p: &mut Parser<'_>, m: Marker) {
    if p.at_word("open") {
        p.bump();
    }
    p.bump(); // `module`
    name(p);
    if p.expect(L_BRACE) {
        while !p.at(R_BRACE) && !p.at_end() {
            module_directive(p);
        }
        p.expect(R_BRACE);
    }
    m.complete(p, MODULE_DECL);
}

/// `requires static a.b;`, `exports a.b to c, d;` and the like: a flat list
/// of tokens.
fn module_directive(p: &mut Parser<'_>) {
    let m = p.start();
    let start = p.pos();
    let mut list_word = None;
    if p.at_word("requires") {
        p.bump();
        let mut seen = Vec::new();
        while p.at(STATIC_KW) || (p.at_word("transitive") && !matches!(p.nth(1), SEMI | DOT)) {
            check_repeated(p, &mut seen);
            p.bump();
        }
    } else if p.at_word("exports") || p.at_word("opens") {
        p.bump();
        list_word = Some("to");
    } else if p.at_word("uses") {
        p.bump();
    } else if p.at_word("provides") {
        p.bump();
        list_word = Some("with");
    } else {
        p.error("expected a module directive");
    }
    let tokens = p.pos();
    if tokens > start {
        let provides = list_word == Some("with");
        flat_name(p);
        if let Some(word) = list_word {
            if p.at_word(word) {
                p.bump();
                flat_name(p);
                while p.eat(COMMA) {
                    flat_name(p);
                }
            } else if provides {
                p.error("expected `with`");
            }
        }
    }
    if !p.at(SEMI) {
        p.expect(SEMI);
        while !p.at(SEMI) && !p.at(R_BRACE) && !p.at_end() {
            p.bump();
        }
    }
    p.eat(SEMI);
    m.complete(p, MODULE_DIRECTIVE);
}

/// A possibly qualified name, without a node of its own.
fn flat_name(p: &mut Parser<'_>) {
    p.expect(IDENT);
    while p.eat(DOT) {
        p.expect(IDENT);
    }
}

/// A possibly qualified name: `a.b.c`.
fn name(p: &mut Parser<'_>) {
    let m = p.start();
    p.expect(IDENT);
    while p.at(DOT) && p.nth(1) == IDENT {
        p.bump();
        p.bump();
    }
    m.complete(p, NAME);
}

/// Whether the current token starts a modifier (an annotation or a modifier
/// keyword). `in_member` distinguishes class-body context, where `default`
/// and `synchronized` are modifiers, from statement context, where they
/// begin statements or switch labels.
fn at_modifier(p: &Parser<'_>, in_member: bool) -> bool {
    match p.current() {
        AT => p.nth(1) != INTERFACE_KW,
        DEFAULT_KW => in_member && !matches!(p.nth(1), COLON | ARROW),
        SYNCHRONIZED_KW => in_member,
        IDENT => at_sealed(p) || at_non_sealed(p),
        kind => kind.is_modifier_keyword(),
    }
}

/// `sealed` is only a modifier when a declaration can follow it.
fn at_sealed(p: &Parser<'_>) -> bool {
    p.at_word("sealed")
        && (matches!(p.nth(1), CLASS_KW | INTERFACE_KW | ENUM_KW | AT)
            || p.nth(1).is_modifier_keyword()
            || p.is_word_at(p.pos() + 1, "non"))
}

fn at_non_sealed(p: &Parser<'_>) -> bool {
    let i = p.pos();
    p.at_word("non")
        && p.nth(1) == MINUS
        && p.is_word_at(i + 2, "sealed")
        && p.joint_at(i)
        && p.joint_at(i + 1)
}

/// Parses annotations and modifier keywords. Returns whether there were any.
fn modifiers(p: &mut Parser<'_>, in_member: bool) -> bool {
    p.sealed = false;
    p.sealed_or_not = false;

    if !at_modifier(p, in_member) {
        return false;
    }
    let m = p.start();
    let mut seen = Vec::new();
    while at_modifier(p, in_member) {
        if p.at(AT) {
            annotation(p);
            continue;
        }
        check_repeated(p, &mut seen);
        if !in_member && !matches!(p.current(), FINAL_KW | ABSTRACT_KW | STRICTFP_KW) {
            p.error("this modifier is not allowed here");
        }
        p.sealed_or_not |= at_non_sealed(p) || at_sealed(p);
        if at_non_sealed(p) {
            p.bump();
            p.bump();
        }
        p.bump();
    }
    p.sealed = seen.contains(&"sealed");
    m.complete(p, MODIFIERS);
    true
}

/// Reports the modifier here if it is one of those `seen` before it.
fn check_repeated<'t>(p: &mut Parser<'t>, seen: &mut Vec<&'t str>) {
    let word = p.text_at(p.pos());
    if seen.contains(&word) {
        p.error("repeated modifier");
    }
    seen.push(word);
}

fn annotation(p: &mut Parser<'_>) {
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump(); // `@`
    name(p);
    if p.at(L_PAREN) {
        let args = p.start();
        p.bump();
        if p.at(IDENT) && p.nth(1) == EQ {
            loop {
                let pair = p.start();
                p.expect(IDENT);
                p.expect(EQ);
                element_value(p);
                pair.complete(p, ANNOTATION_PAIR);
                if !p.eat(COMMA) {
                    break;
                }
            }
        } else if !p.at(R_PAREN) {
            element_value(p);
        }
        p.expect(R_PAREN);
        args.complete(p, ANNOTATION_ARGS);
    }
    m.complete(p, ANNOTATION);
    p.leave();
}

fn element_value(p: &mut Parser<'_>) {
    match p.current() {
        AT => annotation(p),
        L_BRACE => exprs::array_init(p),
        _ => {
            exprs::conditional(p);
        }
    }
}

fn at_record_decl(p: &Parser<'_>) -> bool {
    p.at_word("record") && p.nth(1) == IDENT && matches!(p.nth(2), L_PAREN | LT)
}

fn at_type_decl(p: &Parser<'_>) -> bool {
    match p.current() {
        CLASS_KW | INTERFACE_KW | ENUM_KW => true,
        AT => p.nth(1) == INTERFACE_KW,
        IDENT => at_record_decl(p),
        _ => false,
    }
}

/// Parses a type declaration whose modifiers are already inside `m`. The
/// caller must have checked [`at_type_decl`].
fn type_decl(p: &mut Parser<'_>, m: Marker) -> CompletedMarker {
    // The name is next, but for `@interface` where it is one further on.
    // Constructors are told from methods without a type by it.
    let name = p.text_at(p.pos() + if p.at(AT) { 2 } else { 1 });
    let outer = p.type_name.replace(name);
    let outer_body = p.body;
    p.body = match p.current() {
        CLASS_KW | ENUM_KW => Body::Class,
        INTERFACE_KW | AT => Body::Interface,
        _ => Body::Record,
    };
    let sealed = p.sealed;

    if types::is_restricted(name) {
        p.error(&format!("`{name}` cannot be the name of a type"));
    }
    let kind = match p.current() {
        CLASS_KW => {
            p.bump();
            p.expect_name();
            if p.at(LT) {
                types::type_params(p);
            }
            if p.at(EXTENDS_KW) {
                let clause = p.start();
                p.bump();
                types::type_(p);
                clause.complete(p, EXTENDS_CLAUSE);
            }
            type_list_clause(p, IMPLEMENTS_CLAUSE);
            permits_clause(p, sealed);
            class_body(p);
            CLASS_DECL
        }
        INTERFACE_KW => {
            p.bump();
            p.expect_name();
            if p.at(LT) {
                types::type_params(p);
            }
            type_list_clause(p, EXTENDS_CLAUSE);
            permits_clause(p, sealed);
            class_body(p);
            INTERFACE_DECL
        }
        ENUM_KW => {
            p.bump();
            p.expect_name();
            type_list_clause(p, IMPLEMENTS_CLAUSE);
            enum_body(p);
            ENUM_DECL
        }
        AT => {
            p.bump();
            p.bump(); // `interface`
            p.expect_name();
            class_body(p);
            ANNOTATION_TYPE_DECL
        }
        _ => {
            p.bump(); // `record`
            p.expect_name();
            if p.at(LT) {
                types::type_params(p);
            }
            let start = p.pos();
            param_list(p);
            check_components(p, start);
            type_list_clause(p, IMPLEMENTS_CLAUSE);
            class_body(p);
            RECORD_DECL
        }
    };
    p.type_name = outer;
    p.body = outer_body;
    m.complete(p, kind)
}

/// Reports what a record's components cannot have though a method's parameters
/// can. They start at the `(` at token `start`.
fn check_components(p: &mut Parser<'_>, start: usize) {
    // In how many `(` or `{`, and `<`, a token is.
    let mut nested = 0;
    let mut angles = 0;
    for i in start..p.pos() {
        match p.kind_at(i) {
            L_PAREN | L_BRACE => nested += 1,
            R_PAREN | R_BRACE => nested -= 1,
            LT if nested == 1 => angles += 1,
            GT if nested == 1 => angles -= 1,
            _ => {}
        }
        if p.kind_at(i) == FINAL_KW {
            p.error_at_token(i, "a record component cannot have modifiers");
        }
        if nested == 1
            && angles == 0
            && p.kind_at(i) == L_BRACK
            && p.kind_at(i - 1) == IDENT
            && p.kind_at(i + 1) == R_BRACK
        {
            let mut next = i;
            while p.kind_at(next) == L_BRACK {
                next += 2;
            }
            if matches!(p.kind_at(next), COMMA | R_PAREN) {
                p.error_at_token(i, "the brackets of a record component go on its type");
            }
        }
    }
}

/// An optional `permits` clause, which only a sealed type can have.
fn permits_clause(p: &mut Parser<'_>, sealed: bool) {
    if p.at_word("permits") && !sealed {
        p.error("only a `sealed` type can have a `permits` clause");
    }
    type_list_clause(p, PERMITS_CLAUSE);
}

/// An optional `extends`, `implements`, `permits` or `throws` clause.
fn type_list_clause(p: &mut Parser<'_>, kind: SyntaxKind) {
    let at_clause = match kind {
        EXTENDS_CLAUSE => p.at(EXTENDS_KW),
        IMPLEMENTS_CLAUSE => p.at(IMPLEMENTS_KW),
        THROWS_CLAUSE => p.at(THROWS_KW),
        _ => p.at_word("permits"),
    };
    if !at_clause {
        return;
    }
    let m = p.start();
    p.bump();
    loop {
        types::type_(p);
        if !p.eat(COMMA) {
            break;
        }
    }
    m.complete(p, kind);
}

fn class_body(p: &mut Parser<'_>) {
    if !p.at(L_BRACE) {
        p.error("expected `{`");
        return;
    }
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump();
    members(p);
    p.expect(R_BRACE);
    m.complete(p, CLASS_BODY);
    p.leave();
}

/// The body of an anonymous class or an enum constant, which can have no
/// constructor.
fn unnamed_class_body(p: &mut Parser<'_>) {
    let outer = p.type_name.take();
    let outer_body = std::mem::replace(&mut p.body, Body::Class);
    p.in_brackets(class_body);
    p.type_name = outer;
    p.body = outer_body;
}

fn enum_body(p: &mut Parser<'_>) {
    if !p.at(L_BRACE) {
        p.error("expected `{`");
        return;
    }
    if !p.enter() {
        return;
    }
    let m = p.start();
    p.bump();
    // `enum E {,}`
    if p.at(COMMA) && matches!(p.nth(1), SEMI | R_BRACE) {
        p.bump();
    }
    while p.at(IDENT) || p.at(AT) {
        let constant = p.start();
        modifiers(p, true);
        p.expect(IDENT);
        if p.at(L_PAREN) {
            exprs::arg_list(p);
        }
        if p.at(L_BRACE) {
            unnamed_class_body(p);
        }
        constant.complete(p, ENUM_CONSTANT);
        if !p.eat(COMMA) {
            break;
        }
    }
    if p.eat(SEMI) {
        members(p);
    }
    if !p.at(R_BRACE) {
        p.error("expected `,`, `;` or `}`");
        members(p);
    }
    p.expect(R_BRACE);
    m.complete(p, CLASS_BODY);
    p.leave();
}

fn members(p: &mut Parser<'_>) {
    while !p.at(R_BRACE) && !p.at_end() {
        let before = p.pos();
        member(p);
        if p.pos() == before {
            p.err_and_bump("expected a field, method, or nested type");
        }
    }
}

fn member(p: &mut Parser<'_>) {
    if p.at(SEMI) {
        let m = p.start();
        p.bump();
        m.complete(p, EMPTY_DECL);
        return;
    }
    let m = p.start();
    let start = p.pos();
    let has_modifiers = modifiers(p, true);
    if p.at(L_BRACE) {
        if has_modifiers && !(p.kind_at(start) == STATIC_KW && p.pos() == start + 1) {
            p.error("an initializer can only be `static`");
        }
        match p.body {
            Body::Interface => p.error("an interface cannot have initializers"),
            Body::Record if !has_modifiers => {
                p.error("a record cannot have instance initializers");
            }
            _ => {}
        }
        stmts::block(p);
        m.complete(p, INITIALIZER_BLOCK);
        return;
    }
    if at_type_decl(p) {
        type_decl(p, m);
        return;
    }
    if (p.at(LT) || p.at(IDENT)) && at_constructor(p) {
        if p.at(LT) {
            types::type_params(p);
        }
        if p.type_name.is_none_or(|name| !p.at_word(name)) {
            p.error("a method needs a return type, and a constructor the name of its class");
        } else if p.body == Body::Interface {
            p.error("an interface cannot have constructors");
        }
        p.bump();
        // The canonical constructor of a record can leave out its parameters.
        if p.at(L_PAREN) || p.body != Body::Record {
            param_list(p);
            type_list_clause(p, THROWS_CLAUSE);
        }
        stmts::block(p);
        m.complete(p, CONSTRUCTOR_DECL);
    } else if p.at(LT) || p.at(VOID_KW) || types::at_type_start(p) {
        if p.sealed_or_not {
            p.error("only a type can be `sealed` or `non-sealed`");
        }
        let is_static = (start..p.pos()).any(|i| p.kind_at(i) == STATIC_KW);
        field_or_method(p, m, is_static);
    } else {
        p.error("expected a field, method, or nested type");
        if has_modifiers {
            m.complete(p, ERROR);
        } else {
            m.abandon(p);
        }
    }
}

/// Whether what comes after the modifiers is a constructor: a name, after
/// type parameters if there are any, and no type before it.
fn at_constructor(p: &Parser<'_>) -> bool {
    let name = if p.at(LT) {
        match types::la_type_args(p, p.pos()) {
            Some(end) => end,
            None => return false,
        }
    } else {
        p.pos()
    };
    p.kind_at(name) == IDENT && matches!(p.kind_at(name + 1), L_PAREN | L_BRACE)
}

/// A field or a method, whose modifiers are already inside `m`.
fn field_or_method(p: &mut Parser<'_>, m: Marker, is_static: bool) {
    let generic = p.at(LT);
    if generic {
        types::type_params(p);
    }
    let void = p.at(VOID_KW);
    types::type_or_void(p);
    if p.at(IDENT) && (void || p.nth(1) == L_PAREN) {
        p.expect_name();
        param_list(p);
        if !void {
            dims(p);
        }
        type_list_clause(p, THROWS_CLAUSE);
        if p.at(DEFAULT_KW) {
            let default = p.start();
            p.bump();
            element_value(p);
            default.complete(p, DEFAULT_VALUE);
        }
        if p.at(L_BRACE) {
            stmts::block(p);
        } else {
            p.expect(SEMI);
        }
        m.complete(p, METHOD_DECL);
    } else {
        if p.at_word("_") {
            p.error(UNNAMED_NOT_ALLOWED);
        }
        if generic {
            p.error("a field cannot have type parameters");
        }
        if p.body == Body::Record && !is_static {
            p.error("a record can only have `static` fields");
        }
        declarators(p, p.body == Body::Interface);
        p.expect(SEMI);
        m.complete(p, FIELD_DECL);
    }
}

/// What `_` is reported with where a name is needed: it stands for a local
/// variable, a parameter of a lambda or a `catch`, or a part of a pattern
/// that is not used.
pub(crate) const UNNAMED_NOT_ALLOWED: &str = "`_` cannot be used as a name here";

/// Variables, which may all `need_values`. Returns how many there are.
fn declarators(p: &mut Parser<'_>, need_values: bool) -> usize {
    let mut count = 0;
    loop {
        count += 1;
        let m = p.start();
        p.expect(IDENT);
        dims(p);
        if p.eat(EQ) {
            if p.at(L_BRACE) {
                exprs::array_init(p);
            } else {
                exprs::expr(p);
            }
        } else if need_values {
            p.error("a field of an interface needs a value");
        }
        m.complete(p, VARIABLE_DECLARATOR);
        if !p.eat(COMMA) {
            return count;
        }
    }
}

/// Array brackets after a name, as in `int a[]`.
fn dims(p: &mut Parser<'_>) {
    while types::at_dim(p) {
        types::dim(p);
    }
}

fn param_list(p: &mut Parser<'_>) {
    let m = p.start();
    p.expect(L_PAREN);
    if !p.at(R_PAREN) {
        let first = p.pos();
        loop {
            let last = p.pos();
            param(p, false);
            if last != first && p.kind_at(p.pos() - 1) == THIS_KW {
                p.error_at_token(p.pos() - 1, "a receiver has to be the first parameter");
            }
            if !p.eat(COMMA) {
                break;
            }
            check_varargs(p, last);
        }
    }
    p.expect(R_PAREN);
    m.complete(p, PARAM_LIST);
}

/// After the `,` that follows a parameter, which starts at token `start`: only
/// the last can take any number of arguments.
fn check_varargs(p: &mut Parser<'_>, start: usize) {
    if let Some(i) = (start..p.pos()).find(|i| p.kind_at(*i) == ELLIPSIS) {
        p.error_at_token(i, "only the last parameter can have `...`");
    }
}

/// A formal parameter, record component, or receiver parameter. A lambda's
/// can go unnamed, as `_`.
fn param(p: &mut Parser<'_>, unnamed: bool) {
    let m = p.start();
    modifiers(p, false);
    if unnamed {
        types::type_or_var(p);
    } else {
        types::type_(p);
    }
    let annotated = p.at(AT);
    while p.at(AT) {
        annotation(p); // annotations on a varargs ellipsis
    }
    let varargs = if annotated {
        p.expect(ELLIPSIS)
    } else {
        p.eat(ELLIPSIS)
    };
    if !p.eat(THIS_KW) {
        if unnamed {
            p.expect(IDENT);
        } else {
            p.expect_name();
        }
        if p.at(DOT) && p.nth(1) == THIS_KW {
            p.bump();
            p.bump();
        }
        if varargs && types::at_dim(p) {
            p.error("expected `,` or `)`");
        }
        dims(p);
    }
    m.complete(p, PARAM);
}
