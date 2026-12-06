//! What may be imported where: the layering of a project, written down.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use roxmltree::{Document, Node, ParsingOptions};
use weavejig_syntax::{SyntaxKind::*, TextRange, TextSize, child_node, child_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::pattern::Pattern;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A project of any size has rules about which of its parts may use which:
/// the model does not import the user interface, nothing imports
/// `java.sql` but the storage layer. This rule holds the imports of each
/// file to such rules, which are written in a file of their own, in the
/// XML format of Checkstyle's `ImportControl`:
///
/// ```xml
/// <import-control pkg="com.example">
///   <allow pkg="java"/>
///   <disallow pkg="java.sql"/>
///   <subpackage name="storage">
///     <allow pkg="java.sql"/>
///   </subpackage>
/// </import-control>
/// ```
///
/// The rules of the innermost `subpackage` (or `file`) that a file is in
/// are tried first, in the order they are written, and the first that
/// matches an import decides; without one, the rules of the package
/// around it are tried, and so on outwards. An import that nothing
/// matches is not allowed, unless `strategyOnMismatch` says otherwise.
///
/// `file` names the document, from where the configuration is. Without
/// it the rule reports nothing.
pub(crate) struct ImportControl;

static META: RuleMeta = RuleMeta::new(
    "import-control",
    "imports should be ones the project's import rules allow",
)
.checkstyle_configured("ImportControl")
.opt_in()
.options(&[
    OptionSpec {
        name: "file",
        default: OptionDefault::Str(""),
        help: "the file of import rules, in the XML format of Checkstyle's `ImportControl`; a path from the directory of the configuration",
    },
    OptionSpec {
        name: "path",
        default: OptionDefault::Regex(".*"),
        help: "the files that are checked, by a pattern found in their paths",
    },
]);

/// What decides when no rule matches an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mismatch {
    /// The rules of the package around this one.
    Parent,
    Allowed,
    Disallowed,
}

/// An `allow` or `disallow`.
#[derive(Debug)]
struct Guard {
    allow: bool,
    /// For a package: whether its subpackages are not meant.
    matches: Matcher,
    /// Whether the rule is for its own package only, not those inside it.
    local_only: bool,
}

#[derive(Debug)]
enum Matcher {
    Class(String),
    Package {
        name: String,
        exact: bool,
    },
    Pattern(Pattern),
    /// A pattern that could not be read matches nothing.
    Never,
}

impl Matcher {
    fn matches(&self, import: &str) -> bool {
        match self {
            Matcher::Class(name) => import == name,
            Matcher::Package { name, exact } => import
                .strip_prefix(name.as_str())
                .and_then(|rest| rest.strip_prefix('.'))
                .is_some_and(|rest| !exact || !rest.contains('.')),
            Matcher::Pattern(pattern) => pattern.matches_whole(import),
            Matcher::Never => false,
        }
    }
}

/// The root, a `subpackage` or a `file`.
#[derive(Debug)]
struct Scope {
    /// What it is for: a package and those inside it, or a file by name.
    of: Of,
    guards: Vec<Guard>,
    inner: Vec<Scope>,
    mismatch: Mismatch,
}

#[derive(Debug)]
enum Of {
    Package(String),
    /// A package whose name is a pattern: the pattern for the name itself,
    /// and for the packages inside it.
    PackagePattern(Pattern, Pattern),
    File(String),
    FilePattern(Pattern),
    Never,
}

impl Scope {
    fn is_for(&self, package: &str, file: &str) -> bool {
        match &self.of {
            Of::Package(name) => package
                .strip_prefix(name.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.')),
            Of::PackagePattern(exactly, inside) => {
                exactly.matches_whole(package) || inside.matches_whole(package)
            }
            Of::File(name) => file == name,
            Of::FilePattern(pattern) => pattern.matches_whole(file),
            Of::Never => false,
        }
    }

    /// Whether it is for `package` itself, not just a package around it.
    /// A file's scope is.
    fn is_exactly(&self, package: &str) -> bool {
        match &self.of {
            Of::Package(name) => package == name,
            Of::PackagePattern(exactly, _) => exactly.matches_whole(package),
            Of::File(_) | Of::FilePattern(_) => true,
            Of::Never => false,
        }
    }

    /// The scopes a file is in, outermost first: this one, then the first
    /// of those inside it that is for the file, and so on.
    fn chain<'a>(&'a self, package: &str, file: &str, out: &mut Vec<&'a Scope>) {
        out.push(self);
        if let Some(inner) = self.inner.iter().find(|inner| inner.is_for(package, file)) {
            inner.chain(package, file, out);
        }
    }
}

fn attribute_is(node: Node<'_, '_>, name: &str, value: &str) -> bool {
    node.attribute(name)
        .is_some_and(|given| given.trim() == value)
}

/// Reads a scope and those inside it. `package` is the name of the package
/// around it, as a pattern if `in_pattern` says that one around it was
/// given as one.
fn scope(node: Node<'_, '_>, package: Option<(&str, bool)>) -> Scope {
    let regex = attribute_is(node, "regex", "true");
    let (of, here) = match (node.tag_name().name(), package) {
        ("file", _) => {
            let name = node.attribute("name").unwrap_or("");
            let of = if regex {
                Pattern::new(name).map_or(Of::Never, Of::FilePattern)
            } else {
                Of::File(name.to_string())
            };
            (
                of,
                package.map(|(name, pattern)| (name.to_string(), pattern)),
            )
        }
        (_, around) => {
            let own = node
                .attribute("pkg")
                .or(node.attribute("name"))
                .unwrap_or("");
            // Inside a package given as a pattern, a plain name is part
            // of one: its dots are dots.
            let (full, pattern) = match around {
                None => (own.to_string(), regex),
                Some((around, true)) if !regex => {
                    (format!("{around}\\.{}", regex::escape(own)), true)
                }
                Some((around, true)) => (format!("{around}\\.{own}"), true),
                Some((around, false)) if regex => {
                    (format!("{}\\.{own}", regex::escape(around)), true)
                }
                Some((around, false)) => (format!("{around}.{own}"), false),
            };
            let of = if pattern {
                match (
                    Pattern::new(&full),
                    Pattern::new(&format!("(?:{full})\\..*")),
                ) {
                    (Ok(exactly), Ok(inside)) => Of::PackagePattern(exactly, inside),
                    _ => Of::Never,
                }
            } else {
                Of::Package(full.clone())
            };
            (of, Some((full, pattern)))
        }
    };
    let mismatch = match node.attribute("strategyOnMismatch").map(str::trim) {
        Some("allowed") => Mismatch::Allowed,
        Some("disallowed") => Mismatch::Disallowed,
        Some(_) => Mismatch::Parent,
        // Nothing is around the root to ask.
        None if package.is_none() => Mismatch::Disallowed,
        None => Mismatch::Parent,
    };
    let mut guards = Vec::new();
    let mut inner = Vec::new();
    for child in node.children().filter(Node::is_element) {
        match child.tag_name().name() {
            "allow" | "disallow" => guards.extend(guard(child)),
            "subpackage" | "file" => inner.push(scope(
                child,
                here.as_ref()
                    .map(|(name, pattern)| (name.as_str(), *pattern)),
            )),
            _ => {}
        }
    }
    Scope {
        of,
        guards,
        inner,
        mismatch,
    }
}

fn guard(node: Node<'_, '_>) -> Option<Guard> {
    let regex = attribute_is(node, "regex", "true");
    let exact = attribute_is(node, "exact-match", "true");
    let pattern = |pattern: String| Pattern::new(&pattern).map_or(Matcher::Never, Matcher::Pattern);
    let matches = if let Some(class) = node.attribute("class") {
        if regex {
            pattern(class.to_string())
        } else {
            Matcher::Class(class.to_string())
        }
    } else {
        // Without either, a rule about modules: the imports this rule
        // sees are not ones.
        let package = node.attribute("pkg")?;
        match (regex, exact) {
            (true, true) => pattern(format!("(?:{package})\\.[^.]+")),
            (true, false) => pattern(format!("(?:{package})\\..*")),
            (false, exact) => Matcher::Package {
                name: package.to_string(),
                exact,
            },
        }
    };
    Some(Guard {
        allow: node.tag_name().name() == "allow",
        matches,
        local_only: attribute_is(node, "local-only", "true"),
    })
}

fn read(path: &Path) -> Result<Scope, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document =
        Document::parse_with_options(&text, options).map_err(|error| error.to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "import-control" {
        return Err("it is not an `import-control` document".to_string());
    }
    Ok(scope(root, None))
}

type Loaded = Arc<Result<Scope, String>>;

/// The documents read so far: each is read once, however many files are
/// checked against it.
static DOCUMENTS: LazyLock<Mutex<HashMap<PathBuf, Loaded>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn document(path: PathBuf) -> Loaded {
    let mut documents = DOCUMENTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(known) = documents.get(&path) {
        return Arc::clone(known);
    }
    let loaded = Arc::new(read(&path));
    documents.insert(path, Arc::clone(&loaded));
    loaded
}

/// Whether the rules allow `import` in a file whose scopes are `chain`,
/// outermost first.
fn allows(chain: &[&Scope], local: bool, import: &str) -> bool {
    for (depth, scope) in chain.iter().enumerate().rev() {
        let innermost = local && depth + 1 == chain.len();
        let decided = scope
            .guards
            .iter()
            .filter(|guard| innermost || !guard.local_only)
            .find(|guard| guard.matches.matches(import));
        if let Some(guard) = decided {
            return guard.allow;
        }
        match scope.mismatch {
            Mismatch::Allowed => return true,
            Mismatch::Disallowed => return false,
            Mismatch::Parent => {}
        }
    }
    false
}

impl Rule for ImportControl {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let file = ctx.options.str("file");
        if file.is_empty() {
            return;
        }
        // The whole path, as Checkstyle has it: a pattern may ask for a
        // separator before the first directory the command line names.
        let path = ctx.path.map(|path| {
            std::fs::canonicalize(path)
                .or_else(|_| std::path::absolute(path))
                .unwrap_or_else(|_| path.to_path_buf())
        });
        if let Some(path) = &path
            && !ctx.options.matches("path", &path.to_string_lossy())
        {
            return;
        }
        let rules = match ctx.base {
            Some(base) => base.join(file),
            None => PathBuf::from(file),
        };
        let loaded = document(rules);
        let root = match &*loaded {
            Ok(root) => root,
            Err(why) => {
                out.push(Diagnostic::new(
                    &META,
                    TextRange::empty(TextSize::new(0)),
                    format!("the import rules in `{file}` cannot be read: {why}"),
                ));
                return;
            }
        };
        let imports = ast::imports(ctx.root);
        let package = ast::package_name(ctx.root);
        let name = ctx
            .path
            .and_then(|path| path.file_stem())
            .map(|stem| stem.to_string_lossy())
            .unwrap_or_default();
        if !root.is_for(&package, &name) {
            // Reported once, at the package declaration. A file without
            // one is in no package the rules could be about.
            if let Some(declaration) = child_node(ctx.root, PACKAGE_DECL) {
                let at = child_token(&declaration, PACKAGE_KW)
                    .map_or(declaration.text_range(), |keyword| keyword.text_range());
                out.push(Diagnostic::new(
                    &META,
                    at,
                    format!(
                        "the import rules in `{file}` say nothing about the package `{package}`"
                    ),
                ));
            }
            return;
        }
        let mut chain = Vec::new();
        root.chain(&package, &name, &mut chain);
        // A rule for its own package only is for a file right in it.
        let local = chain
            .last()
            .is_some_and(|innermost| innermost.is_exactly(&package));
        for (node, import) in imports {
            let written = if import.is_wildcard {
                format!("{}.*", import.name)
            } else {
                import.name.clone()
            };
            if !allows(&chain, local, &written) {
                out.push(Diagnostic::new(
                    &META,
                    node.text_range(),
                    format!("the import of `{written}` is not allowed here by the project's import rules"),
                ));
            }
        }
    }
}
