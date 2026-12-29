use std::ffi::OsString;
use std::path::Path;

use weavejig_syntax::{SyntaxKind::*, TextRange, TextSize, child_token};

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

/// A `package-info.java` file is where a package is described, in the
/// Javadoc comment before its `package` line. This rule reports the file
/// when the comment is not there.
pub(crate) struct MissingJavadocPackage;

static MISSING_META: RuleMeta = RuleMeta::new(
    "missing-javadoc-package",
    "a `package-info.java` file should have a Javadoc comment",
)
.checkstyle("MissingJavadocPackage")
.opt_in();

impl Rule for MissingJavadocPackage {
    fn meta(&self) -> &'static RuleMeta {
        &MISSING_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let is_package_info = ctx
            .path
            .and_then(|path| path.file_name())
            .is_some_and(|name| name == "package-info.java");
        if !is_package_info {
            return;
        }
        let Some(keyword) = ctx
            .root
            .children()
            .find(|node| node.kind() == PACKAGE_DECL)
            .and_then(|package| child_token(&package, PACKAGE_KW))
        else {
            return;
        };
        // The comment may stand before the package's annotations or after
        // them; what counts is that the last one before `package` is one.
        let before = keyword.text_range().start();
        let documented = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .take_while(|token| token.text_range().end() <= before)
            .filter(|token| token.kind().is_comment())
            .last()
            .is_some_and(|comment| {
                crate::javadoc::is_javadoc(comment.text()) || crate::javadoc::is_markdown(&comment)
            });
        if !documented {
            out.push(Diagnostic::new(
                &MISSING_META,
                keyword.text_range(),
                "this `package-info.java` has no Javadoc comment for its package",
            ));
        }
    }
}
