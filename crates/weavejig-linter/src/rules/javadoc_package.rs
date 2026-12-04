use std::ffi::OsString;
use std::path::Path;

use weavejig_syntax::{TextRange, TextSize};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A package is documented in a `package-info.java` file in its directory.
/// This rule reports directories of Java files that have none, and ones
/// that still have the `package.html` it replaced.
///
/// The finding is about a directory, and is reported once: in the first
/// Java file of the directory, by name. Source that does not come from a
/// file is not checked.
pub(crate) struct JavadocPackage;

static META: RuleMeta = RuleMeta::new(
    "javadoc-package",
    "each package should have a `package-info.java` file",
)
.checkstyle("JavadocPackage")
.opt_in()
.options(&[OptionSpec {
    name: "allow-legacy",
    default: OptionDefault::Bool(false),
    help: "whether a `package.html` file will do instead",
}]);

/// The name of the first Java file in `dir`, in byte order. A
/// `module-info.java` is not part of any package, and does not count.
fn first_java_file(dir: &Path) -> Option<OsString> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name())
        .filter(|name| {
            Path::new(name).extension().is_some_and(|ext| ext == "java")
                && name != "module-info.java"
        })
        .min()
}

impl Rule for JavadocPackage {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(path) = ctx.path else {
            return;
        };
        let dir = match path.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir,
            _ => Path::new("."),
        };
        if path.file_name() != first_java_file(dir).as_deref() {
            return;
        }
        let has_info = dir.join("package-info.java").is_file();
        let has_html = dir.join("package.html").is_file();
        let message = match (has_info, has_html) {
            (true, true) => {
                "the package has a `package-info.java`; its `package.html` should be removed"
            }
            (true, false) => return,
            (false, true) if ctx.options.bool("allow-legacy") => return,
            (false, _) => "the package has no `package-info.java` file",
        };
        out.push(Diagnostic::new(
            &META,
            TextRange::empty(TextSize::new(0)),
            message,
        ));
    }
}
