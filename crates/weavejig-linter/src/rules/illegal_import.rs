use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Pattern, Rule, RuleMeta};

/// Imports from packages that code should not depend on. By default `sun.*`,
/// which is internal to the JDK and may change or disappear.
pub(crate) struct IllegalImport;

static META: RuleMeta = RuleMeta::new(
    "illegal-import",
    "imports from forbidden packages (by default `sun.*`) should be avoided",
)
.checkstyle("IllegalImport")
.options(&[
    OptionSpec {
        name: "packages",
        default: OptionDefault::List(&["sun"]),
        help: "packages whose members, and those of their subpackages, must not be imported",
    },
    OptionSpec {
        name: "classes",
        default: OptionDefault::List(&[]),
        help: "fully qualified names that must not be imported",
    },
    OptionSpec {
        name: "regexp",
        default: OptionDefault::Bool(false),
        help: "whether `packages` and `classes` are regular expressions: one for a package must match the start of the import up to a `.`, one for a class the whole of it",
    },
]);

impl Rule for IllegalImport {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (packages, classes) = (ctx.options.list("packages"), ctx.options.list("classes"));
        // As regular expressions, each has to match the whole import.
        let patterns: Vec<Pattern> = if ctx.options.bool("regexp") {
            let packages = packages
                .iter()
                .filter(|package| !package.is_empty())
                .map(|package| format!("^(?:^{package}\\..*)$"));
            let classes = classes
                .iter()
                .filter(|class| !class.is_empty())
                .map(|class| format!("^(?:{class})$"));
            packages
                .chain(classes)
                .filter_map(|pattern| Pattern::new(&pattern).ok())
                .collect()
        } else {
            Vec::new()
        };
        for (node, import) in ast::imports(ctx.root) {
            let star = if import.is_wildcard { ".*" } else { "" };
            let illegal = if ctx.options.bool("regexp") {
                let text = format!("{}{star}", import.name);
                patterns.iter().any(|pattern| pattern.is_match(&text))
            } else {
                // `sun.misc.Unsafe` and `sun.misc.*` are from `sun`, and so
                // is `sun.*`, whose name is the package itself.
                let from_package = packages.iter().any(|package| {
                    import
                        .name
                        .strip_prefix(package.as_str())
                        .is_some_and(|rest| {
                            rest.starts_with('.') || (rest.is_empty() && import.is_wildcard)
                        })
                });
                // The members of a class, imported with `*`, are not it.
                from_package || (!import.is_wildcard && classes.contains(&import.name))
            };
            if illegal {
                out.push(Diagnostic::new(
                    &META,
                    node.text_range(),
                    format!("import of `{}{star}` is not allowed", import.name),
                ));
            }
        }
    }
}
