use std::cell::LazyCell;
use std::collections::HashSet;

use weavejig_syntax::{
    SyntaxKind::{self, *},
    SyntaxNode, SyntaxToken, TextRange, child_node,
};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A modifier that says what the language already says:
///
/// - `public` and `abstract` on interface methods; `public`, `static` and
///   `final` on interface fields; `public` and `static` on types nested in
///   an interface;
/// - `abstract` on an interface; `static` on a nested interface, enum or
///   record; `final` on a record;
/// - `final` on a method that cannot be overridden anyway: a private one,
///   one of a final or anonymous class, or a static one of an enum;
/// - `final` on the parameters of a method without a body, on the
///   resources of a `try`, and on unnamed variables (`_`);
/// - a visibility modifier on an enum constructor, and `public` on the
///   constructor of a class or record that cannot be seen from outside its
///   package;
/// - `strictfp`, which has done nothing since Java 17.
///
/// Checkstyle does not count the members of an annotation type as public,
/// and so calls `public` redundant on the constructor of a class nested in
/// one. Removing it there would change what the constructor is visible to,
/// so this rule does not.
pub(crate) struct RedundantModifier;

static META: RuleMeta = RuleMeta::new(
    "redundant-modifier",
    "modifiers that the language already implies should be removed",
)
.checkstyle("RedundantModifier")
.fixable()
.options(&[
    OptionSpec {
        name: "jdk-version",
        default: OptionDefault::Int(22),
        help: "the version of Java the code is written for: `strictfp` is redundant from 17, `final` on an unnamed variable from 22",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "method",
            "variable",
            "annotation-field",
            "interface",
            "constructor",
            "class",
            "enum",
            "resource",
            "annotation",
            "record",
            "pattern-variable",
            "catch",
            "lambda",
        ]),
        help: "the kinds of declaration whose modifiers are checked; `catch` and `lambda` are their unnamed parameters",
    },
]);

fn report(meta: &'static RuleMeta, modifier: &SyntaxToken, why: &str, out: &mut Vec<Diagnostic>) {
    let description = format!("remove `{}`", modifier.text());
    out.push(unfixed(meta, modifier, why).with_fix(description, vec![removal(modifier)]));
}

fn unfixed(meta: &'static RuleMeta, modifier: &SyntaxToken, why: &str) -> Diagnostic {
    let message = format!("redundant `{}`: {why}", modifier.text());
    Diagnostic::new(meta, modifier.text_range(), message)
}

fn removal(modifier: &SyntaxToken) -> Edit {
    // The modifier goes with the space after it.
    let mut end = modifier.text_range().end();
    if let Some(space) = modifier
        .next_token()
        .filter(|next| next.kind() == WHITESPACE)
        && !space.text().contains(['\n', '\r'])
    {
        end = space.text_range().end();
    }
    Edit::delete(TextRange::new(modifier.text_range().start(), end))
}

/// Reports each of `kinds` that `node` has.
fn check(node: &SyntaxNode, kinds: &[SyntaxKind], why: &str, out: &mut Vec<Diagnostic>) {
    for kind in kinds {
        if let Some(modifier) = ast::modifier(node, *kind) {
            report(&META, &modifier, why, out);
        }
    }
}

/// The type `member` is declared in, and whether that is an anonymous class
/// or the body of an enum constant.
fn owner_of(member: &SyntaxNode) -> Option<(SyntaxNode, bool)> {
    let owner = ast::owner(member)?;
    let anonymous = matches!(owner.kind(), NEW_EXPR | ENUM_CONSTANT);
    Some((owner, anonymous))
}

impl Rule for RedundantModifier {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = node.kind();
        let token = match kind {
            PARAM => match node.parent().map(|parent| parent.kind()) {
                Some(CATCH_CLAUSE) => Some("catch"),
                _ => Some("lambda"),
            },
            _ => ast::declaration_kind(node),
        };
        if !token.is_some_and(|token| {
            ctx.options
                .list("tokens")
                .iter()
                .any(|wanted| wanted == token)
        }) {
            return;
        }
        let jdk = ctx.options.int("jdk-version");
        if kind == RESOURCE {
            check(node, &[FINAL_KW], "a resource is implicitly final", out);
            return;
        }
        // `final` on a variable that has no name to assign to.
        let unnamed = match kind {
            LOCAL_VAR_DECL => node
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .all(|declarator| ast::name_text(&declarator) == "_"),
            PARAM | TYPE_PATTERN => ast::name_text(node) == "_",
            _ => false,
        };
        if unnamed && jdk >= 22 {
            check(
                node,
                &[FINAL_KW],
                "an unnamed variable cannot be assigned",
                out,
            );
            return;
        }
        if !kind.is_type_decl() && !matches!(kind, METHOD_DECL | FIELD_DECL | CONSTRUCTOR_DECL) {
            return;
        }
        let owner = owner_of(node);
        let in_interface = owner
            .as_ref()
            .is_some_and(|(owner, _)| ast::is_interface(owner));

        if kind != FIELD_DECL && kind != CONSTRUCTOR_DECL && jdk >= 17 {
            check(
                node,
                &[STRICTFP_KW],
                "it has had no effect since Java 17",
                out,
            );
        }
        match kind {
            METHOD_DECL if in_interface => {
                check(
                    node,
                    &[PUBLIC_KW, ABSTRACT_KW],
                    "interface methods are implicitly public and, without a body, abstract",
                    out,
                );
            }
            FIELD_DECL if in_interface => {
                check(
                    node,
                    &[PUBLIC_KW, STATIC_KW, FINAL_KW],
                    "interface fields are implicitly public, static and final",
                    out,
                );
            }
            _ if kind.is_type_decl() && in_interface => {
                check(
                    node,
                    &[PUBLIC_KW, STATIC_KW],
                    "types nested in an interface are implicitly public and static",
                    out,
                );
            }
            _ => {}
        }
        match kind {
            INTERFACE_DECL | ANNOTATION_TYPE_DECL => {
                check(
                    node,
                    &[ABSTRACT_KW],
                    "interfaces are implicitly abstract",
                    out,
                );
                if !in_interface {
                    check(
                        node,
                        &[STATIC_KW],
                        "nested interfaces are implicitly static",
                        out,
                    );
                }
            }
            ENUM_DECL if !in_interface => {
                check(
                    node,
                    &[STATIC_KW],
                    "nested enums are implicitly static",
                    out,
                );
            }
            RECORD_DECL => {
                check(node, &[FINAL_KW], "records are implicitly final", out);
                if !in_interface {
                    check(
                        node,
                        &[STATIC_KW],
                        "nested records are implicitly static",
                        out,
                    );
                }
            }
            METHOD_DECL => {
                if !in_interface {
                    self.final_method(node, owner.as_ref(), out);
                }
                if ast::body(node).is_none() {
                    for param in ast::params(node) {
                        check(
                            &param,
                            &[FINAL_KW],
                            "the parameter of a method without a body cannot be assigned",
                            out,
                        );
                    }
                }
            }
            CONSTRUCTOR_DECL => {
                let Some((owner, _)) = owner else {
                    return;
                };
                if owner.kind() == ENUM_DECL {
                    check(
                        node,
                        &[PRIVATE_KW, PUBLIC_KW, PROTECTED_KW],
                        "enum constructors are implicitly private",
                        out,
                    );
                } else if matches!(owner.kind(), CLASS_DECL | RECORD_DECL)
                    // The compact constructor of a record is left alone.
                    && child_node(node, PARAM_LIST).is_some()
                    // A protected class is let be wherever it is, as
                    // Checkstyle has it.
                    && !ast::has_modifier(&owner, PROTECTED_KW)
                    && !ast::is_visible_outside(&owner)
                {
                    check(
                        node,
                        &[PUBLIC_KW],
                        "the class is not public, so its constructor cannot be more visible",
                        out,
                    );
                }
            }
            _ => {}
        }
    }
}

impl RedundantModifier {
    /// `final` on a method that nothing could override.
    fn final_method(
        &self,
        method: &SyntaxNode,
        owner: Option<&(SyntaxNode, bool)>,
        out: &mut Vec<Diagnostic>,
    ) {
        // `@SafeVarargs` needs the method to be final or static.
        if ast::has_annotation(method, "SafeVarargs") {
            return;
        }
        let why = if ast::has_modifier(method, PRIVATE_KW) {
            "a private method cannot be overridden"
        } else {
            match owner {
                Some((_, true)) => "a method of an anonymous class cannot be overridden",
                Some((owner, false)) if ast::has_modifier(owner, FINAL_KW) => "the class is final",
                // The constants of an enum can override its methods, but
                // not its static ones.
                Some((owner, false))
                    if owner.kind() == ENUM_DECL && ast::has_modifier(method, STATIC_KW) =>
                {
                    "a static method of an enum cannot be overridden"
                }
                _ => return,
            }
        };
        check(method, &[FINAL_KW], why, out);
    }
}

/// A modifier that says nothing in a compact source file, which has
/// methods and fields outside of any class: nothing else could use them,
/// so they are not `public` or `private`, and as there is one object of
/// the class that is not written down, they need not be `static`. Nor can
/// a method be overridden, so it need not be `final`; `strictfp` has done
/// nothing since Java 17.
pub(crate) struct RedundantModifierCompactSource;

static COMPACT_META: RuleMeta = RuleMeta::new(
    "redundant-modifier-compact-source",
    "the methods and fields of a compact source file need no visibility and no `static`",
)
.checkstyle("RedundantModifierCompactSource")
.opt_in()
.fixable();

/// Whether a type in a compact source file may use one of the file's static
/// fields or methods by its name. In a record, an enum, an interface or a
/// static class, there is no object that it could belong to instead.
fn is_static_needed(file: &SyntaxNode) -> bool {
    let names: HashSet<String> = file
        .children()
        .filter(|member| ast::has_modifier(member, STATIC_KW))
        .flat_map(|member| match member.kind() {
            METHOD_DECL => vec![ast::name_text(&member)],
            FIELD_DECL => member
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .map(|variable| ast::name_text(&variable))
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    !names.is_empty()
        && file
            .descendants()
            .filter(|node| node.kind().is_type_decl())
            .flat_map(|ty| ty.descendants())
            .any(|node| match node.kind() {
                NAME_EXPR => names.contains(&ast::name_text(&node)),
                METHOD_CALL if ast::receiver(&node).is_none() => {
                    ast::call(&node).is_some_and(|(name, _)| names.contains(name.text()))
                }
                _ => false,
            })
}

impl Rule for RedundantModifierCompactSource {
    fn meta(&self) -> &'static RuleMeta {
        &COMPACT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[COMPILATION_UNIT]
    }

    fn check_node(&self, node: &SyntaxNode, _: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // Static members may use one another, so all of them stay or none.
        let is_static_needed = LazyCell::new(|| is_static_needed(node));
        for member in node.children() {
            let is_method = member.kind() == METHOD_DECL;
            if !is_method && member.kind() != FIELD_DECL {
                continue;
            }
            for modifier in child_node(&member, MODIFIERS).iter().flat_map(ast::tokens) {
                let why = match modifier.kind() {
                    PUBLIC_KW | PROTECTED_KW | PRIVATE_KW => {
                        "nothing outside of a compact source file can use its members"
                    }
                    STATIC_KW => {
                        "a compact source file has one object, which its members belong to"
                    }
                    FINAL_KW if is_method => {
                        "a method of a compact source file cannot be overridden"
                    }
                    STRICTFP_KW if is_method => "`strictfp` has no effect since Java 17",
                    _ => continue,
                };
                if modifier.kind() == STATIC_KW && *is_static_needed {
                    out.push(unfixed(&COMPACT_META, &modifier, why));
                } else {
                    report(&COMPACT_META, &modifier, why, out);
                }
            }
        }
    }
}
