use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use weavejig_syntax::{
    SyntaxKind::*, SyntaxNode, TextRange, TextSize, next_significant_token, prev_significant_token,
};

use crate::ast;
use crate::javadoc;
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::util::delete_lines;
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// An import whose name nothing in the file uses.
///
/// A name counts as used if it appears in code, or in a Javadoc reference
/// such as `{@link Name}` or `@throws Name`, or, in Markdown (`///`),
/// `[Name]`. Checkstyle does not read Markdown. Wildcard imports are never
/// reported: what they bring in cannot be known from the file alone. An
/// import of a type in `java.lang` is always reported: nothing needs it.
pub(crate) struct UnusedImports;

static META: RuleMeta = RuleMeta::new(
    "unused-imports",
    "imports that nothing uses should be removed",
)
.checkstyle("UnusedImports")
.fixable()
.options(&[OptionSpec {
    name: "process-javadoc",
    default: OptionDefault::Bool(true),
    help: "whether a reference in a Javadoc comment counts as a use",
}]);

impl Rule for UnusedImports {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports = ast::imports(ctx.root);
        if imports.iter().all(|(_, import)| import.is_wildcard) {
            return;
        }
        let javadoc = if ctx.options.bool("process-javadoc") {
            JavadocUse::AsCheckstyleReads
        } else {
            JavadocUse::Ignored
        };
        let used = used_names(ctx.root, javadoc);
        for (node, import) in imports {
            let Some(name) = import.simple_name() else {
                continue;
            };
            // An import of a `java.lang` type is never needed, used or not.
            let needless = !import.is_static && import.qualifier() == "java.lang";
            if used.contains(name) && !needless {
                continue;
            }
            out.push(
                Diagnostic::new(
                    &META,
                    node.text_range(),
                    format!("unused import `{}`", import.name),
                )
                .with_fix(
                    "remove the import",
                    vec![delete_lines(ctx, node.text_range())],
                ),
            );
        }
    }
}

/// Which references in Javadoc comments count as uses of a name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum JavadocUse {
    Ignored,
    /// The references Checkstyle finds, in comments it can parse.
    AsCheckstyleReads,
    /// The references PMD finds, which looks for them with patterns.
    AsPmdReads,
}

/// Every name the file could be using an import for: identifiers that are
/// not qualified by something before them, and names in Javadoc references.
///
/// A name does not count where it means a type the file itself declares:
/// inside the scope of `class Entry`, `Entry` is not the imported one.
pub(super) fn used_names(root: &SyntaxNode, javadoc: JavadocUse) -> HashSet<String> {
    let mut declared: HashMap<String, Vec<TextRange>> = HashMap::new();
    for node in root.descendants().filter(|node| node.kind().is_type_decl()) {
        if let (Some(name), Some(scope)) = (ast::name(&node), node.parent()) {
            declared
                .entry(name.text().to_string())
                .or_default()
                .push(scope.text_range());
        }
    }
    let shadowed = |name: &str, at: TextSize| {
        declared
            .get(name)
            .is_some_and(|scopes| scopes.iter().any(|scope| scope.contains(at)))
    };

    let mut used = HashSet::new();
    let mut token = root.first_token();
    while let Some(current) = token {
        token = current.next_token();
        let at = current.text_range().start();
        match current.kind() {
            IDENT => {
                let Some(parent) = current.parent() else {
                    continue;
                };
                // The names in the imports themselves do not count.
                if parent.kind() == NAME
                    && parent
                        .parent()
                        .is_some_and(|p| matches!(p.kind(), IMPORT_DECL | PACKAGE_DECL))
                {
                    continue;
                }
                // `a.b`: only `a` can be an imported name. Nor is the name
                // of a method being declared a use of anything.
                let qualified = prev_significant_token(&current)
                    .is_some_and(|previous| matches!(previous.kind(), DOT | COLON_COLON));
                // Checkstyle takes the second name of a type to be an
                // imported one when type arguments follow it:
                // `Map.Entry<K, V>` uses an import of `Entry`.
                let qualified = qualified
                    && !(javadoc != JavadocUse::AsPmdReads
                        && parent.kind() == NAMED_TYPE
                        && parent
                            .children_with_tokens()
                            .filter(|child| child.kind() == IDENT)
                            .nth(1)
                            .is_some_and(|second| second.text_range() == current.text_range())
                        && next_significant_token(&current).is_some_and(|next| next.kind() == LT));
                if !qualified && parent.kind() != METHOD_DECL && !shadowed(current.text(), at) {
                    used.insert(current.text().to_string());
                }
            }
            // A comment Checkstyle cannot read the parts of names nothing,
            // as it has it.
            BLOCK_COMMENT
                if javadoc == JavadocUse::AsPmdReads && javadoc::is_javadoc(current.text()) =>
            {
                pmd_javadoc_references(current.text(), &mut used);
            }
            BLOCK_COMMENT
                if javadoc == JavadocUse::AsCheckstyleReads
                    && javadoc::is_javadoc(current.text())
                    && !javadoc::Javadoc::of(&current).malformed =>
            {
                let mut names = HashSet::new();
                javadoc_references(current.text(), &mut names);
                used.extend(names.into_iter().filter(|name| !shadowed(name, at)));
            }

            LINE_COMMENT
                if javadoc != JavadocUse::Ignored && javadoc::starts_markdown(&current) =>
            {
                let text = javadoc::markdown_text(&current);

                if javadoc == JavadocUse::AsPmdReads {
                    pmd_javadoc_references(&text, &mut used);
                } else {
                    let mut names = HashSet::new();
                    javadoc_references(&text, &mut names);
                    used.extend(names.into_iter().filter(|name| !shadowed(name, at)));
                }
            }
            _ => {}
        }
    }
    used
}

/// A type and member as PMD looks for them after `@see` and `{@link`:
/// `package.Class#member(Param, Param)`, every part of it optional. The
/// first group is the type, the second the parameters.
const PMD_REFERENCE: &str = r"((?:[A-Za-z][A-Za-z0-9_]*\.)*(?:[A-Za-z][A-Za-z0-9_]*))?(?:#[A-Za-z0-9_]*(?:\(([.A-Za-z0-9_\s,\[\]]*)\))?)?";

static PMD_REFERENCES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        // A link in Markdown.
        format!(r"\[{PMD_REFERENCE}\]"),
        format!(r"@see\s+{PMD_REFERENCE}"),
        format!(r"\{{@link(?:plain)?\s+{PMD_REFERENCE}[\s\}}]"),
        r"\{@value\s+([A-Za-z][A-Za-z0-9_]*)[\s#\}]".to_string(),
        r"@throws\s+([A-Za-z][A-Za-z0-9_]*)".to_string(),
        r"@exception\s+([A-Za-z][A-Za-z0-9_]*)".to_string(),
    ]
    .iter()
    .map(|pattern| Regex::new(&format!("(?-u){pattern}")).expect("a valid pattern"))
    .collect()
});

/// The names a Javadoc comment refers to, as PMD has it: the first part
/// of the type after `@see`, `{@link`, `{@value`, `@throws` and
/// `@exception`, and of the parameter types of a member named there.
fn pmd_javadoc_references(comment: &str, used: &mut HashSet<String>) {
    let mut add = |name: &str| {
        let first = name
            .trim()
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .unwrap_or_default();
        if !first.is_empty() {
            used.insert(first.to_string());
        }
    };
    // Only Markdown has links in brackets.
    let is_markdown = !comment.starts_with("/*");
    // A reference may be broken over lines; the `*` each line starts with
    // is not part of it.
    let text: String = comment
        .lines()
        .map(|line| line.trim_start().trim_start_matches('*'))
        .collect::<Vec<_>>()
        .join("\n");
    for (i, pattern) in PMD_REFERENCES.iter().enumerate() {
        if i == 0 && !is_markdown {
            continue;
        }
        for found in pattern.captures_iter(&text) {
            if let Some(ty) = found.get(1) {
                add(ty.as_str());
            }
            if let Some(params) = found.get(2) {
                params.as_str().split(',').for_each(&mut add);
            }
        }
    }
}

/// A possibly qualified Java name.
const NAME_PATTERN: &str = r"[\p{L}_$][\p{L}\p{N}_$]*(?:\.[\p{L}_$][\p{L}\p{N}_$]*)*";

/// What an inline tag refers to: `{@link Ref}` and the like.
static INLINE_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\{@(?:link|linkplain|value)\s+([^}]*)\}").expect("valid pattern")
});

/// What a block tag refers to: `@see Ref`, `@throws Ref`.
static BLOCK_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^@(?:see|throws|exception)\s+([^\n]*)").expect("valid pattern")
});

/// A link in Markdown: `[Ref]`, or `[text][Ref]`.
static MARKDOWN_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\[\s*((?:{NAME_PATTERN})?(?:#[^\[\]()]*(?:\([^()]*\))?)?)\s*\]"
    ))
    .expect("valid pattern")
});

/// The types of a referenced member's parameters: `(A, b.C)`.
static ARGUMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"[(,]\s*({NAME_PATTERN})")).expect("valid pattern"));

static FIRST_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^{NAME_PATTERN}")).expect("valid pattern"));

/// Adds the names Javadoc references in `comment` use: for `a.B#c(D, e.F)`,
/// they are `a`, `D` and `e`, the first part of each name.
fn javadoc_references(comment: &str, used: &mut HashSet<String>) {
    let first_part = |name: &str| name.split('.').next().unwrap_or(name).to_string();
    // Without the asterisks that start its lines, so that a reference may
    // run over a line break.
    let is_markdown = !comment.starts_with("/*");
    let text = javadoc::lines(comment).join("\n");
    // An inline tag may stand in the text of a block tag: each is looked
    // for on its own.
    let references = INLINE_REFERENCE
        .captures_iter(&text)
        .chain(BLOCK_REFERENCE.captures_iter(&text))
        .chain(
            MARKDOWN_REFERENCE
                .captures_iter(&text)
                .filter(|_| is_markdown),
        );
    for captures in references {
        let Some(reference) = captures.get(1) else {
            continue;
        };
        let reference = reference.as_str().trim_start();
        if let Some(name) = FIRST_NAME.find(reference) {
            used.insert(first_part(name.as_str()));
        }
        for argument in ARGUMENT.captures_iter(reference) {
            used.insert(first_part(&argument[1]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references() {
        let mut used = HashSet::new();
        javadoc_references(
            "/**\n * See {@link Foo#bar(Baz, java.util.List)} and {@linkplain\n * Map.Entry entries}.\n \
             * {@value Limits#MAX}\n * @see Other\n * @throws Problem if so\n * @see <a href=\"x\">x</a>\n \
             * @param Unrelated x\n */",
            &mut used,
        );
        let mut names: Vec<_> = used.drain().collect();
        names.sort();
        assert_eq!(
            names,
            ["Baz", "Foo", "Limits", "Map", "Other", "Problem", "java"]
        );

        // In Markdown, brackets link too. The text of a link counts as well
        // if it could be a name: better to keep an import too many.

        javadoc_references(
            "See [Foo#bar(Baz)] and [text][Map.Entry], not [two words].\n@see Other",
            &mut used,
        );
        let mut names: Vec<_> = used.into_iter().collect();
        names.sort();
        assert_eq!(names, ["Baz", "Foo", "Map", "Other", "text"]);
    }
}
