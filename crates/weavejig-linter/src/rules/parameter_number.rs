use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// A method with many parameters is hard to call correctly. Group them in
/// an object, or split the method.
pub(crate) struct ParameterNumber;

static META: RuleMeta = RuleMeta::new(
    "parameter-number",
    "methods and constructors should not have too many parameters",
)
.checkstyle("ParameterNumber")
.opt_in()
.options(&[
OptionSpec { name: "tokens", default: OptionDefault::List(&["method", "constructor"]), help: "what is checked: `method`, `constructor`" },
    OptionSpec { name: "ignore-annotated-by", default: OptionDefault::List(&[]), help: "annotations whose methods and constructors are not checked" },

    OptionSpec {
        name: "max",
        default: OptionDefault::Int(7),
        help: "the most parameters a method or constructor may have",
    },
    OptionSpec {
        name: "ignore-overridden-methods",
        default: OptionDefault::Bool(false),
        help: "do not check methods annotated `@Override`, whose parameters are not theirs to choose",
    },
]);

impl Rule for ParameterNumber {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::in_tokens(ctx.options.list("tokens"), node)
            || ast::has_annotation_written(node, ctx.options.list("ignore-annotated-by"))
        {
            return;
        }
        let count = ast::params(node).len() as i64;
        let max = ctx.options.int("max");
        if count <= max
            || (ctx.options.bool("ignore-overridden-methods")
                && ast::has_annotation(node, "Override"))
        {
            return;
        }
        if let Some(name) = ast::name(node) {
            out.push(Diagnostic::new(
                &META,
                name.text_range(),
                format!(
                    "`{}` has {count} parameters; the limit is {max}",
                    name.text()
                ),
            ));
        }
    }
}

/// PMD's count of parameters: a method or constructor with `minimum` of
/// them or more is reported. Private constructors are left alone; they are
/// what builders and factories call, and nobody else has to.
pub(crate) struct ExcessiveParameterList;

static EXCESSIVE_META: RuleMeta = RuleMeta::new(
    "excessive-parameter-list",
    "methods and constructors should not have long parameter lists",
)
.pmd("design", "ExcessiveParameterList")
.opt_in()
.options(&[OptionSpec {
    name: "minimum",
    default: OptionDefault::Int(10),
    help: "the number of parameters from which a method or constructor is reported",
}]);

impl Rule for ExcessiveParameterList {
    fn meta(&self) -> &'static RuleMeta {
        &EXCESSIVE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        match node.kind() {
            METHOD_DECL => {}
            CONSTRUCTOR_DECL if !ast::has_modifier(node, PRIVATE_KW) => {}
            _ => return,
        }
        let count = ast::params(node).len() as i64;
        let minimum = ctx.options.int("minimum");
        if count < minimum {
            return;
        }
        if let Some(name) = ast::name(node) {
            out.push(Diagnostic::new(
                &EXCESSIVE_META,
                name.text_range(),
                format!(
                    "`{}` has {count} parameters; {minimum} or more is too many",
                    name.text()
                ),
            ));
        }
    }
}
