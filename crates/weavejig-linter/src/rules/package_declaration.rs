use std::path::Component;

use weavejig_syntax::{SyntaxKind::*, child_node, child_token, first_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A class belongs in a package, and in the directory the package's name
/// says: `com.example.Foo` in `com/example/Foo.java`. Classes in the
/// unnamed package cannot be imported, and tools that find sources by
/// their package do not find ones that are somewhere else.
pub(crate) struct PackageDeclaration;

static META: RuleMeta = RuleMeta::new(
    "package-declaration",
    "files should declare a package that matches their directory",
)
.checkstyle("PackageDeclaration")
.opt_in()
.options(&[OptionSpec {
    name: "match-directory-structure",
    default: OptionDefault::Bool(true),
    help: "whether the file's directory must end with the package's name",
}]);

impl Rule for PackageDeclaration {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(package) = child_node(ctx.root, PACKAGE_DECL) else {
            // A module declaration is in no package.
            if child_node(ctx.root, MODULE_DECL).is_none()
                && let Some(first) = first_token(ctx.root)
            {
                out.push(Diagnostic::new(
                    &META,
                    first.text_range(),
                    "the file declares no package",
                ));
            }
            return;
        };
        if !ctx.options.bool("match-directory-structure") {
            return;
        }
        let Some(directory) = ctx
            .path
            .and_then(|path| std::path::absolute(path).ok())
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
        else {
            return;
        };
        let name = ast::package_name(ctx.root);
        let mut directories = directory.components().rev();
        let matches = name.rsplit('.').all(|segment| {
            matches!(directories.next(), Some(Component::Normal(directory)) if directory == segment)
        });
        if !matches && let Some(keyword) = child_token(&package, PACKAGE_KW) {
            out.push(Diagnostic::new(
                &META,
                keyword.text_range(),
                format!("package `{name}` does not match the directory the file is in"),
            ));
        }
    }
}
