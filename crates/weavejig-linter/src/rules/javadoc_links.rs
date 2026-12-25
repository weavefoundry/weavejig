//! Rules about what `{@link}` and `{@linkplain}` tags lead to.

use std::collections::HashSet;

use crate::ast::{self, Names};
use crate::javadoc::Javadoc;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// A `{@link}` or `{@linkplain}` tag.
struct Link<'a> {
    /// The offsets of its braces in the comment.
    at: usize,
    close: usize,
    is_plain: bool,
    /// What it leads to, as written: `Type`, `Type#member` or `#member(int)`.
    reference: &'a str,
    has_label: bool,
}

/// The length of the reference at the start of `text`; `None` if there is
/// nothing that can be one.
fn reference_len(text: &str) -> Option<usize> {
    let name_len = |text: &str, extra: &[char]| {
        text.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$') || extra.contains(&c)))
            .unwrap_or(text.len())
    };
    let mut len = name_len(text, &['.', '/']);
    if text[..len].ends_with(['.', '/']) || text.starts_with('.') {
        return None;
    }
    if len > 0 && text[len..].starts_with('<') {
        let mut depth = 0;
        len += 1 + text[len..].find(|c| {
            match c {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
    }
    if let Some(member) = text[len..].strip_prefix('#') {
        // `Type##fragment` leads to a place in the text.
        let member = member.strip_prefix('#').unwrap_or(member);
        len = text.len() - member.len();
        let name = name_len(member, &['-']);
        if name == 0 {
            return None;
        }
        len += name;
        if text[len..].starts_with('(') {
            return Some(len + text[len..].find(')')? + 1);
        }
    }
    let rest = &text[len..];
    (len > 0 && (rest.is_empty() || rest.starts_with(char::is_whitespace))).then_some(len)
}

fn links<'a>(doc: &Javadoc<'a>) -> Vec<Link<'a>> {
    doc.inline_tags()
        .iter()
        .filter(|tag| matches!(tag.name, "link" | "linkplain"))
        .filter_map(|tag| {
            let from = doc.skip_space(tag.content(), tag.close);
            let end = from + reference_len(&doc.text[from..tag.close])?;
            Some(Link {
                at: tag.at,
                close: tag.close,
                is_plain: tag.name == "linkplain",
                reference: &doc.text[from..end],
                has_label: doc.skip_space(end, tag.close) < tag.close,
            })
        })
        .collect()
}

// --- The same link again --------------------------------------------------------------

/// A second link to the same thing in one comment leads nowhere new, and
/// draws attention away from the text.
pub(crate) struct JavadocLinkFirstOccurrence;

static FIRST_META: RuleMeta = RuleMeta::new(
    "javadoc-link-first-occurrence",
    "Javadoc should link to something only where it is first mentioned",
)
.checkstyle("JavadocLinkFirstOccurrence")
.opt_in();

/// `reference` with the package of its type, as far as the file tells. A
/// type that is neither declared nor imported in the file is taken to come
/// from the first `*` import, and without one from `java.lang`.
fn qualified(reference: &str, names: &Names) -> String {
    let type_len = reference.find(['#', '<']).unwrap_or(reference.len());
    let ty = &reference[..type_len];
    let (first, is_simple) = match ty.split_once('.') {
        Some((first, _)) => (first, false),
        None => (ty, true),
    };
    if let Some(imported) = names.imported(first) {
        return format!("{imported}{}", &reference[first.len()..]);
    }
    if !is_simple || ty.is_empty() || !names.types(ty).is_empty() {
        return reference.to_string();
    }
    let package = names
        .imports
        .iter()
        .find(|import| import.is_wildcard && !import.is_static)
        .map_or("java.lang", |import| import.name.as_str());
    format!("{package}.{reference}")
}

impl Rule for JavadocLinkFirstOccurrence {
    fn meta(&self) -> &'static RuleMeta {
        &FIRST_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed || doc.inline.is_empty() {
                continue;
            }
            let links = links(&doc);
            if links.len() < 2 {
                continue;
            }
            let names = ast::names(ctx.root);
            let mut seen = HashSet::new();
            for link in links {
                if !seen.insert(qualified(link.reference, &names)) {
                    out.push(Diagnostic::new(
                        &FIRST_META,
                        doc.range(link.at, link.close + 1),
                        format!("the comment links to `{}` before this", link.reference),
                    ));
                }
            }
        }
    }
}

// --- Links to what everyone knows ---------------------------------------------------------

/// Nobody needs to look up `String`. What else is known that well is up to
/// the project.
pub(crate) struct JavadocLinkWellKnownApi;

static KNOWN_META: RuleMeta = RuleMeta::new(
    "javadoc-link-well-known-api",
    "Javadoc should not link to classes everyone knows",
)
.checkstyle("JavadocLinkWellKnownApi")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "well-known-qualified-packages",
        default: OptionDefault::List(&["java.lang"]),
        help: "packages whose classes should not be linked to by their full name",
    },
    OptionSpec {
        name: "well-known-simple-names",
        default: OptionDefault::List(&["String"]),
        help: "names of classes that should not be linked to",
    },
]);

impl Rule for JavadocLinkWellKnownApi {
    fn meta(&self) -> &'static RuleMeta {
        &KNOWN_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_listed = |option: &str, name: &str| {
            ctx.options
                .list(option)
                .iter()
                .any(|listed| listed.trim() == name)
        };
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed || doc.inline.is_empty() {
                continue;
            }
            for link in links(&doc) {
                let ty = link.reference.split('<').next().unwrap_or_default();
                let (is_known, simple) = match ty.rsplit_once('.') {
                    Some((package, simple)) => (
                        simple.starts_with(char::is_uppercase)
                            && is_listed("well-known-qualified-packages", package),
                        simple,
                    ),
                    None => (is_listed("well-known-simple-names", ty), ty),
                };
                if !is_known || ty.contains('#') {
                    continue;
                }
                let range = doc.range(link.at, link.close + 1);
                let mut diagnostic = Diagnostic::new(
                    &KNOWN_META,
                    range,
                    format!("`{simple}` is known well enough not to be linked to"),
                );
                if !link.is_plain && !link.has_label && !link.reference.contains('\n') {
                    // The text of the link is the name without its package.
                    let text = &link.reference[ty.len() - simple.len()..];
                    diagnostic = diagnostic.with_fix(
                        "write the name as code",
                        vec![Edit::replace(range, format!("{{@code {text}}}"))],
                    );
                }
                out.push(diagnostic);
            }
        }
    }
}
