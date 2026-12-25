//! Rules about how types and their members are declared, and the
//! punctuation that is left over around them.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, child_node,
    child_token, first_token, next_significant_token, prev_significant_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// Where a declaration starts: its first modifier or annotation, if any.
fn start(node: &SyntaxNode) -> TextRange {
    first_token(node).map_or(node.text_range(), |token| token.text_range())
}

/// The types nested in a class come after its fields, constructors and
/// methods, so that the class reads as itself before it reads as a
/// container. Members that follow a nested class, interface or record are
/// reported. (Enums and annotation types may be anywhere.)
pub(crate) struct InnerTypeLast;

static INNER_TYPE_LAST_META: RuleMeta = RuleMeta::new(
    "inner-type-last",
    "nested types should come after the other members",
)
.checkstyle("InnerTypeLast")
.opt_in();

impl Rule for InnerTypeLast {
    fn meta(&self) -> &'static RuleMeta {
        &INNER_TYPE_LAST_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Nothing in a method is looked at: not a class declared there,
        // and not what is nested in one.
        let in_code = node.ancestors().any(|outer| {
            matches!(
                outer.kind(),
                METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR
            )
        });
        if in_code {
            return;
        }
        let late = [FIELD_DECL, METHOD_DECL, CONSTRUCTOR_DECL, INITIALIZER_BLOCK];
        let after_type = node
            .children()
            .skip_while(|child| !matches!(child.kind(), CLASS_DECL | INTERFACE_DECL | RECORD_DECL))
            .skip(1);
        // The elements of an annotation type are let be.
        let in_annotation = node
            .parent()
            .is_some_and(|owner| owner.kind() == ANNOTATION_TYPE_DECL);
        for member in after_type.filter(|member| {
            late.contains(&member.kind()) && !(in_annotation && member.kind() == METHOD_DECL)
        }) {
            out.push(Diagnostic::new(
                &INNER_TYPE_LAST_META,
                start(&member),
                "fields, constructors, methods and initializers should come before nested types",
            ));
        }
    }
}

/// A class with no constructor gets one from the compiler: public, and
/// without a word of documentation. Writing it out says that it is meant.
/// Abstract classes are let be.
pub(crate) struct MissingCtor;

static MISSING_CTOR_META: RuleMeta =
    RuleMeta::new("missing-ctor", "classes should declare a constructor")
        .checkstyle("MissingCtor")
        .opt_in();

impl Rule for MissingCtor {
    fn meta(&self) -> &'static RuleMeta {
        &MISSING_CTOR_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::has_modifier(node, ABSTRACT_KW) {
            return;
        }
        if ast::members(node)
            .iter()
            .any(|member| member.kind() == CONSTRUCTOR_DECL)
        {
            return;
        }
        out.push(Diagnostic::new(
            &MISSING_CTOR_META,
            start(node),
            format!(
                "class `{}` should declare a constructor",
                ast::name_text(node)
            ),
        ));
    }
}

/// Abstract classes are named so that it shows: `AbstractList`. An abstract
/// class whose name does not match `format` is reported, and so is a class
/// that has such a name without being abstract.
pub(crate) struct AbstractClassName;

static ABSTRACT_CLASS_NAME_META: RuleMeta = RuleMeta::new(
    "abstract-class-name",
    "abstract classes, and only they, should be named as such",
)
.checkstyle("AbstractClassName")
.opt_in()
.options(&[
    OptionSpec {
        name: "format",
        default: OptionDefault::Regex("^Abstract.+$"),
        help: "the names of abstract classes",
    },
    OptionSpec {
        name: "ignore-modifier",
        default: OptionDefault::Bool(false),
        help: "whether a class with such a name need not be abstract",
    },
    OptionSpec {
        name: "ignore-name",
        default: OptionDefault::Bool(false),
        help: "whether an abstract class may have another name",
    },
]);

impl Rule for AbstractClassName {
    fn meta(&self) -> &'static RuleMeta {
        &ABSTRACT_CLASS_NAME_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let name = ast::name_text(node);
        let named = ctx.options.matches("format", &name);
        let is_abstract = ast::has_modifier(node, ABSTRACT_KW);
        let message = match (is_abstract, named) {
            (true, false) if !ctx.options.bool("ignore-name") => format!(
                "abstract class `{name}` should have a name that says so: one that matches `{}`",
                ctx.options
                    .regex("format")
                    .map_or("", |format| format.as_str())
            ),
            (false, true) if !ctx.options.bool("ignore-modifier") => {
                format!("class `{name}` is named as an abstract class and should be one")
            }
            _ => return,
        };
        out.push(Diagnostic::new(
            &ABSTRACT_CLASS_NAME_META,
            start(node),
            message,
        ));
    }
}

/// The class a method counts as being in, the way Checkstyle keeps track:
/// it counts up at a class when it is in none, and down at the end of
/// every class, nested ones too. So after a nested class, the rest of the
/// class around it is in no class, until the next class starts.
///
/// `None` if the method is in no class by that count; otherwise the class's
/// name with the package before it.
fn counted_class(method: &SyntaxNode, ctx: &Context<'_>) -> Option<String> {
    let mut depth = 0;
    let mut current = String::new();
    for event in ctx.root.preorder() {
        match event {
            weavejig_syntax::WalkEvent::Enter(node) if node == *method => break,
            weavejig_syntax::WalkEvent::Enter(node)
                if matches!(node.kind(), CLASS_DECL | RECORD_DECL) =>
            {
                if depth == 0 {
                    current = ast::name_text(&node);
                    depth = 1;
                }
            }
            // Only a class counts down again; a record does not.
            weavejig_syntax::WalkEvent::Leave(node) if node.kind() == CLASS_DECL => {
                depth -= 1;
            }
            _ => {}
        }
    }
    if depth != 1 {
        return None;
    }
    let package = ast::package_name(ctx.root);
    Some(if package.is_empty() {
        current
    } else {
        format!("{package}.{current}")
    })
}

/// A `main` method left in a class is often what remains of trying
/// something out. Where a class is meant to be run, name it in
/// `excluded-classes`, a pattern for the full names of classes.
///
/// The rule reports what Checkstyle reports, which loses count of the
/// classes it is in: a `main` method that comes after a nested class is
/// not reported.
pub(crate) struct UncommentedMain;

static UNCOMMENTED_MAIN_META: RuleMeta = RuleMeta::new(
    "uncommented-main",
    "classes should not have a `main` method unless they are meant to be run",
)
.checkstyle("UncommentedMain")
.opt_in()
.options(&[OptionSpec {
    name: "excluded-classes",
    default: OptionDefault::Regex("^$"),
    help: "the full names of the classes that may have a `main` method",
}]);

impl Rule for UncommentedMain {
    fn meta(&self) -> &'static RuleMeta {
        &UNCOMMENTED_MAIN_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ast::name_text(node) != "main"
            || !ast::has_modifier(node, PUBLIC_KW)
            || !ast::has_modifier(node, STATIC_KW)
        {
            return;
        }
        let returns_void =
            ast::declared_type(node).is_some_and(|ty| child_token(&ty, VOID_KW).is_some());
        let params = ast::params(node);
        let [param] = params.as_slice() else {
            return;
        };
        // `String[]`, `String...` or either with `java.lang.` before it.
        let ty = ast::declared_type(param)
            .map(|ty| ast::compact(&ty))
            .unwrap_or_default();
        let varargs = child_token(param, ELLIPSIS).is_some();
        let strings = match ty.strip_prefix("java.lang.").unwrap_or(&ty) {
            "String[]" => !varargs,
            "String" => varargs,
            _ => false,
        };
        if !returns_void || !strings {
            return;
        }
        let Some(class) = counted_class(node, ctx) else {
            return;
        };
        if ctx.options.matches("excluded-classes", &class) {
            return;
        }
        out.push(Diagnostic::new(
            &UNCOMMENTED_MAIN_META,
            start(node),
            "`main` method found; remove it, or name the class in `excluded-classes`",
        ));
    }
}

/// A Java file with nothing in it but comments: what is left when all of
/// a file's code is commented out, and is better deleted.
pub(crate) struct NoCodeInFile;

static NO_CODE_IN_FILE_META: RuleMeta =
    RuleMeta::new("no-code-in-file", "files should contain code")
        .checkstyle("NoCodeInFile")
        .opt_in();

impl Rule for NoCodeInFile {
    fn meta(&self) -> &'static RuleMeta {
        &NO_CODE_IN_FILE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if ctx.root.children().next().is_none() {
            out.push(Diagnostic::new(
                &NO_CODE_IN_FILE_META,
                TextRange::empty(TextSize::new(0)),
                "the file has no code in it",
            ));
        }
    }
}

/// In an interface, fields are `public static final`, methods `public` and
/// mostly `abstract`, and nested types `public static`, whether they say
/// so or not. This rule wants them to say so; each of its options lets one
/// of the modifiers stay unsaid. (`redundant-modifier` is the opposite
/// view; choose one.)
pub(crate) struct InterfaceMemberImpliedModifier;

static INTERFACE_MEMBER_META: RuleMeta = RuleMeta::new(
    "interface-member-implied-modifier",
    "members of interfaces should spell out their implied modifiers",
)
.checkstyle("InterfaceMemberImpliedModifier")
.opt_in()
.options(&[
    OptionSpec {
        name: "violate-implied-public-field",
        default: OptionDefault::Bool(true),
        help: "whether fields must say `public`",
    },
    OptionSpec {
        name: "violate-implied-static-field",
        default: OptionDefault::Bool(true),
        help: "whether fields must say `static`",
    },
    OptionSpec {
        name: "violate-implied-final-field",
        default: OptionDefault::Bool(true),
        help: "whether fields must say `final`",
    },
    OptionSpec {
        name: "violate-implied-public-method",
        default: OptionDefault::Bool(true),
        help: "whether methods must say `public`",
    },
    OptionSpec {
        name: "violate-implied-abstract-method",
        default: OptionDefault::Bool(true),
        help: "whether methods without a body must say `abstract`",
    },
    OptionSpec {
        name: "violate-implied-public-nested",
        default: OptionDefault::Bool(true),
        help: "whether nested types must say `public`",
    },
    OptionSpec {
        name: "violate-implied-static-nested",
        default: OptionDefault::Bool(true),
        help: "whether nested types must say `static`",
    },
]);

impl Rule for InterfaceMemberImpliedModifier {
    fn meta(&self) -> &'static RuleMeta {
        &INTERFACE_MEMBER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::owner(node).is_some_and(|owner| owner.kind() == INTERFACE_DECL) {
            return;
        }
        let has = |kind| ast::has_modifier(node, kind);
        // The modifiers that are implied, each with the option that wants
        // it written.
        let implied: Vec<(&str, &str)> = match node.kind() {
            FIELD_DECL => vec![
                ("final", "violate-implied-final-field"),
                ("public", "violate-implied-public-field"),
                ("static", "violate-implied-static-field"),
            ],
            METHOD_DECL => {
                let mut implied = Vec::new();
                if ast::body(node).is_none()
                    && !has(STATIC_KW)
                    && !has(DEFAULT_KW)
                    && !has(PRIVATE_KW)
                {
                    implied.push(("abstract", "violate-implied-abstract-method"));
                }
                if !has(PRIVATE_KW) {
                    implied.push(("public", "violate-implied-public-method"));
                }
                implied
            }
            // Records and annotation types are let be.
            CLASS_DECL | INTERFACE_DECL | ENUM_DECL => vec![
                ("public", "violate-implied-public-nested"),
                ("static", "violate-implied-static-nested"),
            ],
            _ => return,
        };
        for (modifier, option) in implied {
            let written = ast::modifiers(node).is_some_and(|modifiers| {
                ast::tokens(&modifiers).any(|token| token.text() == modifier)
            });
            if !written && ctx.options.bool(option) {
                out.push(Diagnostic::new(
                    &INTERFACE_MEMBER_META,
                    start(node),
                    format!("the implied modifier `{modifier}` should be written"),
                ));
            }
        }
    }
}

/// An enum, interface or record nested in a class is `static` whether it
/// says so or not. This rule wants it to say so.
pub(crate) struct ClassMemberImpliedModifier;

static CLASS_MEMBER_META: RuleMeta = RuleMeta::new(
    "class-member-implied-modifier",
    "nested enums, interfaces and records should say `static`",
)
.checkstyle("ClassMemberImpliedModifier")
.opt_in()
.options(&[
    OptionSpec {
        name: "violate-implied-static-on-nested-enum",
        default: OptionDefault::Bool(true),
        help: "whether nested enums must say `static`",
    },
    OptionSpec {
        name: "violate-implied-static-on-nested-interface",
        default: OptionDefault::Bool(true),
        help: "whether nested interfaces must say `static`",
    },
    OptionSpec {
        name: "violate-implied-static-on-nested-record",
        default: OptionDefault::Bool(true),
        help: "whether nested records must say `static`",
    },
]);

impl Rule for ClassMemberImpliedModifier {
    fn meta(&self) -> &'static RuleMeta {
        &CLASS_MEMBER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ENUM_DECL, INTERFACE_DECL, RECORD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let option = match node.kind() {
            ENUM_DECL => "violate-implied-static-on-nested-enum",
            INTERFACE_DECL => "violate-implied-static-on-nested-interface",
            RECORD_DECL => "violate-implied-static-on-nested-record",
            _ => return,
        };
        // Wherever it is declared in the class: in a method or an
        // anonymous class too. In an interface everything is static.
        let in_class = node
            .ancestors()
            .skip(1)
            .find(|outer| outer.kind().is_type_decl())
            .is_some_and(|outer| matches!(outer.kind(), CLASS_DECL | ENUM_DECL | RECORD_DECL));
        if !in_class || ast::has_modifier(node, STATIC_KW) || !ctx.options.bool(option) {
            return;
        }
        out.push(Diagnostic::new(
            &CLASS_MEMBER_META,
            start(node),
            "the implied modifier `static` should be written",
        ));
    }
}

/// `new ArrayList<>() {{ add(x); }}` looks like a literal and is a new
/// class each time: one that holds on to the object around it, and that
/// `equals` may not take for the class it extends.
pub(crate) struct AvoidDoubleBraceInitialization;

static DOUBLE_BRACE_META: RuleMeta = RuleMeta::new(
    "avoid-double-brace-initialization",
    "anonymous classes should not be used only for their initializer",
)
.checkstyle("AvoidDoubleBraceInitialization")
.opt_in();

impl Rule for AvoidDoubleBraceInitialization {
    fn meta(&self) -> &'static RuleMeta {
        &DOUBLE_BRACE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node.parent().is_none_or(|parent| parent.kind() != NEW_EXPR) {
            return;
        }
        let mut members = node.children().peekable();
        let initializer = |member: &SyntaxNode| {
            member.kind() == INITIALIZER_BLOCK && !ast::has_modifier(member, STATIC_KW)
        };
        if !members.peek().is_some_and(initializer)
            || !members.all(|member| initializer(&member) || member.kind() == EMPTY_DECL)
        {
            return;
        }
        let Some(open) = child_token(node, L_BRACE) else {
            return;
        };
        out.push(Diagnostic::new(
            &DOUBLE_BRACE_META,
            open.text_range(),
            "anonymous class used only for its initializer; set the object up after creating it",
        ));
    }
}

/// `super();` at the start of a constructor is what the compiler does
/// anyway.
pub(crate) struct AvoidNoArgumentSuperConstructorCall;

static NO_ARG_SUPER_META: RuleMeta = RuleMeta::new(
    "avoid-no-argument-super-constructor-call",
    "constructors should not call `super()` without arguments",
)
.checkstyle("AvoidNoArgumentSuperConstructorCall")
.opt_in();

impl Rule for AvoidNoArgumentSuperConstructorCall {
    fn meta(&self) -> &'static RuleMeta {
        &NO_ARG_SUPER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_CALL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_token(node, IDENT).is_some() {
            return;
        }
        // `super()` itself, not `outer.super()`.
        let Some(target) = node
            .children()
            .next()
            .filter(|first| first.kind() == SUPER_EXPR)
        else {
            return;
        };
        let no_arguments =
            child_node(node, ARG_LIST).is_some_and(|args| args.children().next().is_none());
        if no_arguments {
            out.push(Diagnostic::new(
                &NO_ARG_SUPER_META,
                target.text_range(),
                "`super()` without arguments is what happens anyway; leave it out",
            ));
        }
    }
}

/// Whether an array initializer is one of an annotation's.
fn in_annotation(array: &SyntaxNode) -> bool {
    array
        .ancestors()
        .skip(1)
        .take_while(|ancestor| {
            // In an annotation, or the default of an annotation's element.
            matches!(
                ancestor.kind(),
                ARRAY_INIT | ANNOTATION_PAIR | ANNOTATION_ARGS | DEFAULT_VALUE
            )
        })
        .any(|ancestor| matches!(ancestor.kind(), ANNOTATION_ARGS | DEFAULT_VALUE))
}

/// The comma before the closing brace of an initializer or enum body.
pub(super) fn trailing_comma(node: &SyntaxNode) -> Option<SyntaxToken> {
    let close = child_token(node, R_BRACE)?;
    prev_significant_token(&close)
        .filter(|token| token.kind() == COMMA && token.parent().as_ref() == Some(node))
}

/// An array initializer that is written over several lines ends with a
/// comma, so that adding an element changes one line and elements can be
/// reordered freely. An initializer whose last element shares a line with
/// either brace is let be, unless `always-demand-trailing-comma` is on.
pub(crate) struct ArrayTrailingComma;

static ARRAY_TRAILING_COMMA_META: RuleMeta = RuleMeta::new(
    "array-trailing-comma",
    "multi-line array initializers should end with a comma",
)
.checkstyle("ArrayTrailingComma")
.opt_in()
.options(&[OptionSpec {
    name: "always-demand-trailing-comma",
    default: OptionDefault::Bool(false),
    help: "whether every array initializer needs the comma, however it is laid out",
}]);

impl Rule for ArrayTrailingComma {
    fn meta(&self) -> &'static RuleMeta {
        &ARRAY_TRAILING_COMMA_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ARRAY_INIT]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if in_annotation(node) || trailing_comma(node).is_some() {
            return;
        }
        let (Some(last), Some(open), Some(close)) = (
            node.children().last(),
            child_token(node, L_BRACE),
            child_token(node, R_BRACE),
        ) else {
            return;
        };
        // Where Checkstyle has the last element: at its operator, if it
        // has one. That is also the line it compares with the braces'.
        let root = ast::root_token(&last);
        if !ctx.options.bool("always-demand-trailing-comma") {
            let line = root
                .as_ref()
                .map_or_else(|| ctx.first_line(&last), |token| ctx.line_of(token));
            if line == ctx.line_of(&open) || line == ctx.line_of(&close) {
                return;
            }
        }
        let at = root.map_or_else(|| start(&last), |token| token.text_range());
        out.push(Diagnostic::new(
            &ARRAY_TRAILING_COMMA_META,
            at,
            "array initializer should end with a comma",
        ));
    }
}

/// The opposite taste: no comma after the last element of an array
/// initializer.
pub(crate) struct NoArrayTrailingComma;

static NO_ARRAY_TRAILING_COMMA_META: RuleMeta = RuleMeta::new(
    "no-array-trailing-comma",
    "array initializers should not end with a comma",
)
.checkstyle("NoArrayTrailingComma")
.opt_in();

impl Rule for NoArrayTrailingComma {
    fn meta(&self) -> &'static RuleMeta {
        &NO_ARRAY_TRAILING_COMMA_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ARRAY_INIT]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if in_annotation(node) {
            return;
        }
        if let Some(comma) = trailing_comma(node) {
            out.push(Diagnostic::new(
                &NO_ARRAY_TRAILING_COMMA_META,
                comma.text_range(),
                "array initializer should not end with a comma",
            ));
        }
    }
}

/// No comma after the last constant of an enum.
pub(crate) struct NoEnumTrailingComma;

static NO_ENUM_TRAILING_COMMA_META: RuleMeta = RuleMeta::new(
    "no-enum-trailing-comma",
    "the constants of an enum should not end with a comma",
)
.checkstyle("NoEnumTrailingComma")
.opt_in();

impl Rule for NoEnumTrailingComma {
    fn meta(&self) -> &'static RuleMeta {
        &NO_ENUM_TRAILING_COMMA_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node
            .parent()
            .is_none_or(|parent| parent.kind() != ENUM_DECL)
        {
            return;
        }
        // The comma after the last constant: before the `;` that ends the
        // constants, or the closing brace.
        let comma = ast::tokens(node)
            .filter(|token| token.kind() == COMMA)
            .last()
            .filter(|comma| {
                next_significant_token(comma).is_some_and(|next| {
                    matches!(next.kind(), SEMI | R_BRACE) && next.parent().as_ref() == Some(node)
                })
            });
        if let Some(comma) = comma {
            out.push(Diagnostic::new(
                &NO_ENUM_TRAILING_COMMA_META,
                comma.text_range(),
                "the last enum constant should not be followed by a comma",
            ));
        }
    }
}

/// The `;` after the constants of an enum that has nothing else in it.
pub(crate) struct UnnecessarySemicolonInEnumeration;

static SEMICOLON_IN_ENUM_META: RuleMeta = RuleMeta::new(
    "unnecessary-semicolon-in-enumeration",
    "an enum with only constants needs no semicolon after them",
)
.checkstyle("UnnecessarySemicolonInEnumeration")
.opt_in();

impl Rule for UnnecessarySemicolonInEnumeration {
    fn meta(&self) -> &'static RuleMeta {
        &SEMICOLON_IN_ENUM_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_BODY]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node
            .parent()
            .is_none_or(|parent| parent.kind() != ENUM_DECL)
        {
            return;
        }
        let Some(semicolon) = child_token(node, SEMI) else {
            return;
        };
        // The semicolon that ends the constants is needless when no member
        // follows them.
        let only_constants = node
            .children()
            .all(|member| matches!(member.kind(), ENUM_CONSTANT | EMPTY_DECL));
        // A stray one is reported here when it follows another semicolon;
        // the one right after a member is left to
        // `unnecessary-semicolon-after-type-member-declaration`.
        let strays = node
            .children()
            .filter(|member| member.kind() == EMPTY_DECL)
            .filter_map(|stray| first_token(&stray))
            .filter(|stray| {
                prev_significant_token(stray).is_some_and(|previous| {
                    previous.kind() == SEMI
                        && (previous == semicolon
                            || previous
                                .parent()
                                .is_some_and(|parent| parent.kind() == EMPTY_DECL))
                })
            });
        for needless in only_constants
            .then_some(semicolon.clone())
            .into_iter()
            .chain(strays)
        {
            out.push(Diagnostic::new(
                &SEMICOLON_IN_ENUM_META,
                needless.text_range(),
                "unnecessary semicolon after the enum's constants",
            ));
        }
    }
}

/// A `;` after a member of a type: harmless, and usually what is left of
/// an edit.
pub(crate) struct UnnecessarySemicolonAfterTypeMemberDeclaration;

static SEMICOLON_AFTER_MEMBER_META: RuleMeta = RuleMeta::new(
    "unnecessary-semicolon-after-type-member-declaration",
    "members of a type need no semicolon after them",
)
.checkstyle("UnnecessarySemicolonAfterTypeMemberDeclaration")
.opt_in()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "class",
        "interface",
        "enum",
        "annotation",
        "record",
        "variable",
        "annotation-field",
        "static-init",
        "instance-init",
        "constructor",
        "compact-constructor",
        "method",
        "enum-constant",
    ]),
    help: "the kinds of member a semicolon is looked for after; one that starts the body of a type goes by the type, one after an enum's constants by `enum-constant`",
}]);

impl Rule for UnnecessarySemicolonAfterTypeMemberDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &SEMICOLON_AFTER_MEMBER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EMPTY_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = node.parent().filter(|parent| parent.kind() == CLASS_BODY) else {
            return;
        };
        let Some(semicolon) = first_token(node) else {
            return;
        };
        // One semicolon is reported for what it follows: a member, the
        // opening brace of a named type, or the semicolon that ends an
        // enum's constants. More of them in a row are not.
        let follows = match prev_significant_token(&semicolon) {
            Some(previous) if previous.kind() == L_BRACE => body
                .parent()
                .filter(|owner| {
                    matches!(
                        owner.kind(),
                        CLASS_DECL | INTERFACE_DECL | RECORD_DECL | ANNOTATION_TYPE_DECL
                    )
                })
                .and_then(|owner| ast::declaration_kind(&owner)),
            Some(previous)
                if previous.kind() == SEMI && previous.parent().as_ref() == Some(&body) =>
            {
                // After the constants of an enum that has some, and no
                // comma after the last of them.
                prev_significant_token(&previous)
                    .is_some_and(|last| {
                        last.kind() != COMMA
                            && last
                                .parent_ancestors()
                                .any(|outer| outer.kind() == ENUM_CONSTANT)
                    })
                    .then_some("enum-constant")
            }
            _ => node
                .prev_sibling()
                .filter(|previous| previous.kind() != EMPTY_DECL)
                .map(|previous| ast::declaration_kind(&previous).unwrap_or("variable")),
        };
        let wanted = ctx.options.list("tokens");
        if follows.is_some_and(|kind| wanted.iter().any(|wanted| wanted == kind)) {
            out.push(Diagnostic::new(
                &SEMICOLON_AFTER_MEMBER_META,
                node.text_range(),
                "unnecessary semicolon after a member",
            ));
        }
    }
}

/// A `;` after a top-level type.
pub(crate) struct UnnecessarySemicolonAfterOuterTypeDeclaration;

static SEMICOLON_AFTER_TYPE_META: RuleMeta = RuleMeta::new(
    "unnecessary-semicolon-after-outer-type-declaration",
    "top-level types need no semicolon after them",
)
.checkstyle("UnnecessarySemicolonAfterOuterTypeDeclaration")
.opt_in()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&["class", "interface", "enum", "annotation", "record"]),
    help: "the kinds of type a semicolon is looked for after",
}]);

impl Rule for UnnecessarySemicolonAfterOuterTypeDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &SEMICOLON_AFTER_TYPE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[EMPTY_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if node
            .parent()
            .is_none_or(|parent| parent.kind() != COMPILATION_UNIT)
        {
            return;
        }
        // Right after a type: a second semicolon is not reported.
        let after_type = node
            .prev_sibling()
            .filter(|previous| previous.kind().is_type_decl())
            .is_some_and(|previous| ast::in_tokens(ctx.options.list("tokens"), &previous));
        if after_type {
            out.push(Diagnostic::new(
                &SEMICOLON_AFTER_TYPE_META,
                node.text_range(),
                "unnecessary semicolon after a type",
            ));
        }
    }
}

/// The `;` after the last resource of a `try`. With
/// `allow-when-no-brace-after-semicolon`, as it is, one that ends its line
/// is let be: there it reads like the end of a statement.
pub(crate) struct UnnecessarySemicolonInTryWithResources;

static SEMICOLON_IN_TRY_META: RuleMeta = RuleMeta::new(
    "unnecessary-semicolon-in-try-with-resources",
    "the last resource of a `try` needs no semicolon after it",
)
.checkstyle("UnnecessarySemicolonInTryWithResources")
.opt_in()
.options(&[OptionSpec {
    name: "allow-when-no-brace-after-semicolon",
    default: OptionDefault::Bool(true),
    help: "whether the semicolon may stay when the closing parenthesis is on a later line",
}]);

impl Rule for UnnecessarySemicolonInTryWithResources {
    fn meta(&self) -> &'static RuleMeta {
        &SEMICOLON_IN_TRY_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[RESOURCE_LIST]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(close) = child_token(node, R_PAREN) else {
            return;
        };
        let Some(semicolon) = prev_significant_token(&close)
            .filter(|token| token.kind() == SEMI && token.parent().as_ref() == Some(node))
        else {
            return;
        };
        if ctx.options.bool("allow-when-no-brace-after-semicolon")
            && ctx.line_of(&semicolon) != ctx.line_of(&close)
        {
            return;
        }
        out.push(Diagnostic::new(
            &SEMICOLON_IN_TRY_META,
            semicolon.text_range(),
            "unnecessary semicolon after the last resource",
        ));
    }
}

/// The letters of a hexadecimal literal are capitals: `0xFF`, not `0xff`.
/// One file that mixes the two is harder to compare by eye.
pub(crate) struct HexLiteralCase;

static HEX_LITERAL_CASE_META: RuleMeta = RuleMeta::new(
    "hex-literal-case",
    "hexadecimal literals should use upper-case letters",
)
.checkstyle("HexLiteralCase")
.opt_in();

impl Rule for HexLiteralCase {
    fn meta(&self) -> &'static RuleMeta {
        &HEX_LITERAL_CASE_META
    }

    fn checks_tokens(&self) -> bool {
        true
    }

    fn check_token(&self, token: &SyntaxToken, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !matches!(token.kind(), INT_LITERAL | FLOAT_LITERAL) {
            return;
        }
        let text = token.text();
        let Some(digits) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) else {
            return;
        };
        // What follows a `p` is an exponent in decimal, and its suffix.
        let digits = digits.split(['p', 'P']).next().unwrap_or(digits);
        if digits.bytes().any(|b| (b'a'..=b'f').contains(&b)) {
            out.push(Diagnostic::new(
                &HEX_LITERAL_CASE_META,
                token.text_range(),
                "hexadecimal literal should use upper-case letters",
            ));
        }
    }
}

// --- Sealed types -------------------------------------------------------------

/// A sealed class or interface with no `permits` list is extended only by
/// the types of its own file, which the reader has to find; the list says
/// which they are where the type is declared.
pub(crate) struct SealedShouldHavePermitsList;

static SEALED_META: RuleMeta = RuleMeta::new(
    "sealed-should-have-permits-list",
    "sealed classes and interfaces should list what they permit",
)
.checkstyle("SealedShouldHavePermitsList")
.opt_in();

/// The `sealed` of a declaration; in `non-sealed`, the word follows a `-`.
fn sealed_modifier(node: &SyntaxNode) -> Option<SyntaxToken> {
    ast::tokens(&ast::modifiers(node)?).find(|token| {
        token.kind() == IDENT
            && token.text() == "sealed"
            && token
                .prev_token()
                .is_none_or(|before| before.kind() != MINUS)
    })
}

impl Rule for SealedShouldHavePermitsList {
    fn meta(&self) -> &'static RuleMeta {
        &SEALED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, _ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_node(node, PERMITS_CLAUSE).is_some() {
            return;
        }
        if sealed_modifier(node).is_some() {
            // Reported where the declaration starts, as Checkstyle has it.
            let at = first_token(node).map_or(node.text_range(), |token| token.text_range());
            out.push(Diagnostic::new(
                &SEALED_META,
                at,
                format!(
                    "the sealed type `{}` should say what it permits",
                    ast::name_text(node)
                ),
            ));
        }
    }
}
