//! Names written with more in front of them than the file needs.

use std::collections::HashSet;

use weavejig_syntax::{
    NodeOrToken, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, first_token,
};

use super::jdk_usage::{names_class, supertypes};
use super::needless::{is_jdk_class, is_jdk_name};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// A name qualified with what is in scope without it: `java.util.List`
/// where `List` is imported, `Outer.CONSTANT` inside `Outer`,
/// `Collections.emptyList()` where `emptyList` is imported statically.
///
/// What is in scope is known as far as the file says, as PMD knows it when
/// it is shown no other code: the file's own classes and those above them
/// in the file, its imports, and the classes of the JDK.
pub(crate) struct UnnecessaryFullyQualifiedName;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-fully-qualified-name",
    "a name should not be qualified with what is already in scope",
)
.pmd("codestyle", "UnnecessaryFullyQualifiedName")
.opt_in()
.options(&[
    OptionSpec {
        name: "report-static-methods",
        default: OptionDefault::Bool(true),
        help: "whether a call of a static method that is in scope is reported",
    },
    OptionSpec {
        name: "report-static-fields",
        default: OptionDefault::Bool(true),
        help: "whether a use of a static field that is in scope is reported",
    },
]);

/// The methods every class inherits, which hide those of the classes
/// around it.
const OBJECT_METHODS: &[&str] = &[
    "clone",
    "equals",
    "finalize",
    "getClass",
    "hashCode",
    "notify",
    "notifyAll",
    "toString",
    "wait",
];

/// The names of an expression that is nothing but names: `a.b.C`.
fn dotted(expr: &SyntaxNode) -> Option<Vec<String>> {
    match expr.kind() {
        NAME_EXPR => Some(vec![ast::name_text(expr)]),
        FIELD_ACCESS => {
            let mut names = dotted(&expr.children().next()?)?;
            names.push(member_name(expr)?.text().to_string());
            Some(names)
        }
        _ => None,
    }
}

/// The name a field access or a method call ends in.
fn member_name(node: &SyntaxNode) -> Option<SyntaxToken> {
    ast::tokens(node)
        .filter(|token| token.kind() == IDENT)
        .last()
}

/// The names a type starts with, up to its type arguments.
fn type_names(ty: &SyntaxNode) -> Vec<String> {
    let mut names = Vec::new();
    for element in ty.children_with_tokens() {
        match element {
            NodeOrToken::Token(token) if token.kind() == IDENT => {
                names.push(token.text().to_string());
            }
            NodeOrToken::Token(token) if token.kind() == DOT || token.kind().is_trivia() => {}
            _ => break,
        }
    }
    names
}

fn starts_uppercase(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
}

/// Whether a name reads as that of a class, not of a field: `Entry`, not
/// `MAX_VALUE` or `out`.
fn is_class_like(name: &str) -> bool {
    starts_uppercase(name) && name.chars().any(char::is_lowercase)
}

/// A type declaration, or the body of an anonymous class or of an enum
/// constant.
fn has_members(node: &SyntaxNode) -> bool {
    node.kind().is_type_decl()
        || matches!(node.kind(), NEW_EXPR | ENUM_CONSTANT) && child_node(node, CLASS_BODY).is_some()
}

/// Whether `ty` declares a method called `name`; an enum declares `values`
/// without saying so. (It declares `valueOf` too, which PMD lets be.)
fn declares_method(ty: &SyntaxNode, name: &str) -> bool {
    ty.kind() == ENUM_DECL && name == "values"
        || ast::members(ty)
            .iter()
            .any(|member| member.kind() == METHOD_DECL && ast::name_text(member) == name)
}

/// The libraries PMD is built with, whose classes it knows as it knows
/// the JDK's.
const PMD_LIBRARIES: &[&str] = &[
    "com.google.common.",
    "com.google.gson.",
    "org.apache.commons.io.",
    "org.apache.commons.lang3.",
    "org.jsoup.",
    "org.slf4j.",
];

/// Whether PMD knows the class or package `name` without being shown its
/// code.
fn is_known(name: &str) -> bool {
    // Guava's test library has the package names of Guava, but is not
    // part of it.
    let in_library = PMD_LIBRARIES
        .iter()
        .any(|library| name.starts_with(library))
        && !name.contains(".testing.")
        && !name.ends_with(".testing");
    is_jdk_name(name) || in_library
}

/// The classes a type names as the ones above it: for a class, the one it
/// extends, whose static methods it inherits; and all of them, whose
/// fields it does.
fn written_above(ty: &SyntaxNode, with_interfaces: bool) -> Vec<String> {
    match ty.kind() {
        NEW_EXPR => classes::instantiated(ty)
            .map(|ty| scope::type_text(&ty))
            .into_iter()
            .collect(),
        CLASS_DECL if !with_interfaces => classes::superclass(ty).into_iter().collect(),
        INTERFACE_DECL if !with_interfaces => Vec::new(),
        _ if ty.kind().is_type_decl() => supertypes(ty),
        _ => Vec::new(),
    }
}

/// The field or enum constant `name` that `ty` declares.
fn field_of(ty: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
    scope::field(ty, name)
        .map(|declared| declared.node)
        .or_else(|| {
            ast::members(ty)
                .into_iter()
                .find(|member| member.kind() == ENUM_CONSTANT && ast::name_text(member) == name)
        })
}

struct File<'a, 'c> {
    ctx: &'a Context<'c>,
    package: String,
    imports: Vec<ast::Import>,
}

impl File<'_, '_> {
    /// A type and the types above it that the file declares, nearest
    /// first.
    fn lineage(&self, ty: &SyntaxNode) -> Vec<SyntaxNode> {
        let mut found = vec![ty.clone()];
        let mut next = 0;
        while next < found.len() && found.len() < 12 {
            let current = found[next].clone();
            next += 1;
            let above: Vec<String> = match current.kind() {
                NEW_EXPR => classes::instantiated(&current)
                    .map(|ty| scope::type_text(&ty))
                    .into_iter()
                    .collect(),
                ENUM_CONSTANT => ast::owner(&current)
                    .map(|owner| ast::name_text(&owner))
                    .into_iter()
                    .collect(),
                _ => supertypes(&current),
            };
            for written in above {
                if let Some(declared) = self.ctx.type_named(classes::simple_name(&written))
                    && !found.contains(declared)
                {
                    found.push(declared.clone());
                }
            }
        }
        found
    }

    /// How many of `names` make up a class that is in scope by its simple
    /// name: imported, in `java.lang`, or a class of this file named with
    /// its package.
    fn class_in_scope(&self, names: &[String]) -> Option<usize> {
        for count in 2..=names.len() {
            let simple = &names[count - 1];
            let package = names[..count - 1].join(".");
            let full = format!("{package}.{simple}");
            let imported = self
                .imports
                .iter()
                .find(|import| !import.is_static && import.simple_name() == Some(simple));
            if let Some(import) = imported {
                if import.name == full && is_known(&full) {
                    return Some(count);
                }
                continue;
            }
            if let Some(declared) = self.ctx.type_named(simple) {
                let top_level = declared
                    .parent()
                    .is_some_and(|parent| parent.kind() == COMPILATION_UNIT);
                if top_level && !self.package.is_empty() && package == self.package {
                    return Some(count);
                }
                continue;
            }
            if !starts_uppercase(simple) {
                continue;
            }
            let on_demand = self
                .imports
                .iter()
                .any(|import| !import.is_static && import.is_wildcard && import.name == package);
            if package == "java.lang" || on_demand && is_known(&full) {
                return Some(count);
            }
        }
        None
    }

    /// Whether the member `name` of the class `class` of this file is what
    /// the bare name would mean at `site`: the nearest class around that
    /// has a member of that name has this one.
    fn member_in_scope(
        &self,
        site: &SyntaxNode,
        class: &SyntaxNode,
        name: &str,
        is_method: bool,
    ) -> bool {
        if !is_method && scope::resolve(site, name).is_some_and(|declared| !declared.is_field) {
            return false;
        }
        let of_class = self.lineage(class);
        let mut around = site.ancestors().filter(has_members);
        let innermost = around.next();
        for ty in innermost.iter().cloned().chain(around) {
            for candidate in self.lineage(&ty) {
                if is_method {
                    if declares_method(&candidate, name) {
                        return of_class.contains(&candidate);
                    }
                    continue;
                }
                let Some(field) = field_of(&candidate, name) else {
                    continue;
                };
                // A field cannot be used by its bare name before it is
                // declared, outside of a method.
                let in_method = site
                    .ancestors()
                    .take_while(|ancestor| Some(ancestor) != innermost.as_ref())
                    .any(|ancestor| matches!(ancestor.kind(), METHOD_DECL | CONSTRUCTOR_DECL));
                let forward = innermost.as_ref() == Some(&candidate)
                    && !in_method
                    && field.text_range().start() > site.text_range().start();
                return !forward && of_class.contains(&candidate);
            }
            if is_method && OBJECT_METHODS.contains(&name) {
                return false;
            }
        }
        false
    }

    /// The name of a class of this file in full: its package, the classes
    /// around it, and its own name.
    fn full_name(&self, class: &SyntaxNode) -> String {
        let mut names: Vec<String> = class
            .ancestors()
            .filter(|ancestor| ancestor.kind().is_type_decl())
            .map(|ancestor| ast::name_text(&ancestor))
            .collect();
        if !self.package.is_empty() {
            names.push(self.package.clone());
        }
        names.reverse();
        names.join(".")
    }

    /// Whether PMD knows the class written as `written`: one of the JDK,
    /// or of a library it is built with.
    fn is_known_class(&self, written: &str) -> bool {
        if is_jdk_class(self.ctx, written) {
            return true;
        }
        if written.contains('.') {
            return is_known(written);
        }
        let imported = self
            .imports
            .iter()
            .find(|import| !import.is_static && import.simple_name() == Some(written));
        match imported {
            Some(import) => is_known(&import.name),
            // A class of the file's own package, where that is a library's.
            None => {
                self.ctx.type_named(written).is_none()
                    && starts_uppercase(written)
                    && is_known(&format!("{}.{written}", self.package))
            }
        }
    }

    /// Whether the member `name` of the class `class`, which is not of
    /// this file but known to PMD, is in scope at `site` because a class
    /// around extends that class, and nothing nearer has a member of the
    /// name.
    fn inherited(&self, site: &SyntaxNode, class: &str, name: &str, is_method: bool) -> bool {
        if !is_method && (is_class_like(name) || scope::resolve(site, name).is_some()) {
            return false;
        }
        for ty in site.ancestors().filter(has_members) {
            for candidate in self.lineage(&ty) {
                let declares = if is_method {
                    declares_method(&candidate, name)
                } else {
                    field_of(&candidate, name).is_some()
                };
                if declares {
                    return false;
                }
                if written_above(&candidate, !is_method)
                    .iter()
                    .any(|above| above == class)
                {
                    return self.is_known_class(class);
                }
            }
            if is_method && OBJECT_METHODS.contains(&name) {
                return false;
            }
        }
        false
    }

    /// Whether a static import of a class PMD knows brings `name` in, the
    /// class being the one that `is_class` knows, and nothing nearer hides
    /// it.
    fn statically_imported(
        &self,
        site: &SyntaxNode,
        is_class: impl Fn(&str) -> bool,
        name: &str,
        is_method: bool,
    ) -> bool {
        // What a wildcard brings in is not known; a name that reads as a
        // class's is taken to be one, which is not a field. Nor does PMD
        // take the `valueOf` that every enum has to come in that way.
        let imported = self.imports.iter().any(|import| {
            import.is_static
                && if import.is_wildcard {
                    is_class(&import.name)
                        && if is_method {
                            name != "valueOf"
                        } else {
                            !is_class_like(name)
                        }
                } else {
                    import.simple_name() == Some(name) && is_class(import.qualifier())
                }
        });
        if !imported {
            return false;
        }
        if !is_method && scope::resolve(site, name).is_some() {
            return false;
        }
        !site.ancestors().filter(has_members).any(|ty| {
            self.lineage(&ty).iter().any(|candidate| {
                if is_method {
                    declares_method(candidate, name)
                } else {
                    field_of(candidate, name).is_some()
                }
            })
        })
    }

    /// The qualifier of a field access or method call that could go: the
    /// name of a class whose member is in scope.
    fn member_qualifier(&self, node: &SyntaxNode) -> Option<(SyntaxNode, String, String)> {
        let is_method = node.kind() == METHOD_CALL;
        let option = if is_method {
            "report-static-methods"
        } else {
            "report-static-fields"
        };
        if !self.ctx.options.bool(option) || child_node(node, TYPE_ARGS).is_some() {
            return None;
        }
        let receiver = ast::receiver(node)?;
        let names = dotted(&receiver)?;
        let name = member_name(node)?.text().to_string();
        let first = receiver
            .descendants()
            .find(|part| part.kind() == NAME_EXPR)?;
        if scope::resolve(&first, &names[0]).is_some() {
            return None;
        }
        let qualifier = names.join(".");
        let (simple, package) = names.split_last()?;
        // A class of this file, by its name, or with its package before.
        let own = self.ctx.type_named(simple).filter(|declared| {
            package.is_empty()
                || !self.package.is_empty()
                    && package.join(".") == self.package
                    && declared
                        .parent()
                        .is_some_and(|parent| parent.kind() == COMPILATION_UNIT)
        });
        let in_scope = match own {
            Some(class) => {
                let full = self.full_name(class);
                self.member_in_scope(node, class, &name, is_method)
                    || self.statically_imported(node, |class| class == full, &name, is_method)
            }
            None if package.is_empty() => {
                self.inherited(node, simple, &name, is_method)
                    || self.statically_imported(
                        node,
                        |class| is_known(class) && names_class(self.ctx.root, simple, class),
                        &name,
                        is_method,
                    )
            }
            None => self.statically_imported(
                node,
                |class| is_known(class) && class == qualifier,
                &name,
                is_method,
            ),
        };
        in_scope.then_some((receiver, qualifier, name))
    }
}

impl Rule for UnnecessaryFullyQualifiedName {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let file = File {
            ctx,
            package: ast::package_name(ctx.root),
            imports: ast::imports(ctx.root)
                .into_iter()
                .map(|(_, import)| import)
                .collect(),
        };
        let mut reported = HashSet::new();
        for node in ctx.root.descendants() {
            let found = match node.kind() {
                NAMED_TYPE => {
                    let names = type_names(&node);
                    file.class_in_scope(&names).map(|count| {
                        (
                            node.clone(),
                            names[..count - 1].join("."),
                            names[count - 1].clone(),
                        )
                    })
                }
                ANNOTATION => {
                    let written = ast::annotation_name(&node);
                    let names: Vec<String> = written.split('.').map(str::to_string).collect();
                    let name = child_node(&node, NAME).unwrap_or_else(|| node.clone());
                    file.class_in_scope(&names)
                        .map(|count| (name, names[..count - 1].join("."), names[count - 1].clone()))
                }
                FIELD_ACCESS | METHOD_CALL => file.member_qualifier(&node).or_else(|| {
                    // A class named in full, where an expression starts.
                    let is_whole = node.kind() == FIELD_ACCESS
                        && node.parent().is_none_or(|parent| {
                            parent.kind() != FIELD_ACCESS
                                || parent.children().next().as_ref() != Some(&node)
                        });
                    if !is_whole {
                        return None;
                    }
                    let names = dotted(&node)?;
                    let first = node.descendants().find(|part| part.kind() == NAME_EXPR)?;
                    if scope::resolve(&first, &names[0]).is_some() {
                        return None;
                    }
                    let count = file.class_in_scope(&names)?;
                    Some((
                        node.clone(),
                        names[..count - 1].join("."),
                        names[count - 1].clone(),
                    ))
                }),
                _ => None,
            };
            let Some((at, qualifier, name)) = found else {
                continue;
            };
            if let Some(token) = first_token(&at)
                && reported.insert(token.text_range().start())
            {
                out.push(Diagnostic::new(
                    &META,
                    token.text_range(),
                    format!("`{name}` is in scope: it need not be qualified with `{qualifier}`"),
                ));
            }
        }
    }
}
