use std::collections::{HashMap, HashSet};

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A type written with its package where an import would do: nothing else in
/// the file goes by the same simple name.
pub(crate) struct UnnecessaryFullyQualifiedType;

static META: RuleMeta = RuleMeta::new(
    "unnecessary-fully-qualified-type",
    "types should be imported, not written with their package",
)
.checkstyle("UnnecessaryFullyQualifiedType")
.opt_in();

/// Classes of the JDK that share their simple name with one of another
/// package: importing one of these with a `*` keeps the other from being
/// named without its package.
const SHARED_NAMES: &[(&str, &[&str])] = &[
    ("java.awt", &["Event", "List", "Queue"]),
    ("java.lang.reflect", &["Array", "Module", "Proxy", "Type"]),
    ("java.net", &["Authenticator", "Proxy"]),
    ("java.nio.file", &["Path"]),
    (
        "java.sql",
        &["Array", "Date", "Driver", "Statement", "Time", "Timestamp"],
    ),
    (
        "java.util",
        &["Date", "List", "Locale", "Map", "Queue", "Timer"],
    ),
];

/// Whether a type stands where Checkstyle looks at types: not in the bound
/// of a wildcard or a type parameter, nor after `permits` or before
/// `.class` or `::`.
fn is_looked_at(ty: &SyntaxNode) -> bool {
    let holder = ty
        .ancestors()
        .skip(1)
        .find(|node| node.kind() != ARRAY_TYPE)
        .map(|node| node.kind());
    ty.kind() == NAMED_TYPE
        && !matches!(
            holder,
            Some(TYPE_BOUND | WILDCARD_TYPE | PERMITS_CLAUSE | CLASS_LITERAL | METHOD_REF)
        )
}

/// A type as the file names it.
struct Named {
    /// Empty for one that is named without a package.
    package: String,
    simple: SyntaxToken,
}

impl Named {
    /// The last `.` and what follows it, which may be on a line of its own.
    fn dot_and_name(&self) -> TextRange {
        let mut before = self.simple.prev_token();
        while let Some(token) = before.take_if(|token| token.kind() != DOT) {
            before = token.prev_token();
        }
        let name = self.simple.text_range();
        before.map_or(name, |dot| dot.text_range().cover(name))
    }
}

/// The type `ty` names; `None` for a member of another one, such as
/// `Map.Entry`.
fn named(ty: &SyntaxNode) -> Option<Named> {
    let mut names: Vec<SyntaxToken> = ast::tokens(ty)
        .filter(|token| token.kind() == IDENT)
        .collect();
    let simple = names.pop()?;
    let is_package = names
        .last()
        .is_none_or(|last| last.text().starts_with(char::is_lowercase));
    let names: Vec<&str> = names.iter().map(|name| name.text()).collect();
    is_package.then(|| Named {
        package: names.join("."),
        simple,
    })
}

impl Rule for UnnecessaryFullyQualifiedType {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let types: Vec<Named> = ctx
            .root
            .descendants()
            .filter(is_looked_at)
            .filter_map(|ty| named(&ty))
            .collect();
        // What the file calls by a simple name, with and without a package.
        let mut packages: HashMap<&str, HashSet<&str>> = HashMap::new();
        for ty in &types {
            packages
                .entry(ty.simple.text())
                .or_default()
                .insert(&ty.package);
        }
        let names = ast::names(ctx.root);
        for ty in types.iter().filter(|ty| !ty.package.is_empty()) {
            let simple = ty.simple.text();
            let package = ty.package.as_str();
            if !names.types(simple).is_empty() {
                continue;
            }
            let imported = names.imported(simple);
            if imported.is_some_and(|name| name != format!("{package}.{simple}")) {
                continue;
            }
            let from_everything = || {
                names
                    .imports
                    .iter()
                    .filter(|import| import.is_wildcard && !import.is_static)
                    .map(|import| import.name.as_str())
            };
            let is_in_scope = imported.is_some()
                || package == "java.lang"
                || package == names.package
                || from_everything().any(|name| name == package);
            let is_taken = packages[simple]
                .iter()
                .any(|other| *other != package && !(other.is_empty() && is_in_scope));
            let is_shared = imported.is_none()
                && from_everything().any(|name| {
                    name != package
                        && SHARED_NAMES
                            .iter()
                            .any(|(other, shared)| *other == name && shared.contains(&simple))
                });
            if is_taken || is_shared {
                continue;
            }
            let advice = if is_in_scope {
                "does not need its package"
            } else {
                "can be imported"
            };
            out.push(Diagnostic::new(
                &META,
                ty.dot_and_name(),
                format!("the type `{package}.{simple}` {advice}"),
            ));
        }
    }
}
