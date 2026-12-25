use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token, first_token,
};

use crate::ast;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// Parameters declared `final` cannot be reassigned, so a reader knows that
/// a parameter still holds the caller's value.
///
/// Parameters of methods without a body are left alone: there is nothing
/// that could reassign them. The fix is not offered for a parameter that
/// the body assigns.
pub(crate) struct FinalParameters;

static META: RuleMeta = RuleMeta::new(
    "final-parameters",
    "parameters of methods and constructors should be `final`",
)
.checkstyle("FinalParameters")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "ignore-primitive-types",
        default: OptionDefault::Bool(false),
        help: "do not require `final` on parameters of primitive types",
    },
    OptionSpec {
        name: "ignore-unnamed-parameters",
        default: OptionDefault::Bool(true),
        help: "do not require `final` on parameters named `_`",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["method", "constructor"]),
        help: "what is checked: `method`, `constructor`, `catch`, `for-each`, `pattern-variable`",
    },
]);

impl Rule for FinalParameters {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let wants = |token: &str| {
            ctx.options
                .list("tokens")
                .iter()
                .any(|wanted| wanted == token)
        };
        // What declares the variables, and the code that could assign them.
        let (params, body) = match node.kind() {
            METHOD_DECL | CONSTRUCTOR_DECL if ast::in_tokens(ctx.options.list("tokens"), node) => {
                let Some(body) = ast::body(node) else {
                    return;
                };
                (ast::params(node), body)
            }
            CATCH_CLAUSE if wants("catch") => {
                (child_node(node, PARAM).into_iter().collect(), node.clone())
            }
            FOREACH_STMT if wants("for-each") => (
                child_node(node, LOCAL_VAR_DECL).into_iter().collect(),
                node.clone(),
            ),
            TYPE_PATTERN if wants("pattern-variable") => {
                // A pattern's variable is in scope well beyond the pattern.
                let scope = node
                    .ancestors()
                    .find(|outer| {
                        matches!(
                            outer.kind(),
                            METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | LAMBDA_EXPR
                        )
                    })
                    .unwrap_or_else(|| node.clone());
                (vec![node.clone()], scope)
            }
            _ => return,
        };
        for param in params {
            // The receiver parameter, `Foo this`, is not a variable.
            if ast::has_modifier(&param, FINAL_KW) || child_token(&param, THIS_KW).is_some() {
                continue;
            }
            let name = match param.kind() {
                LOCAL_VAR_DECL => child_node(&param, VARIABLE_DECLARATOR)
                    .as_ref()
                    .and_then(ast::name),
                _ => ast::name(&param),
            };
            let Some(name) = name else {
                continue;
            };
            if name.text() == "_" && ctx.options.bool("ignore-unnamed-parameters") {
                continue;
            }
            let ty = ast::declared_type(&param);
            if ctx.options.bool("ignore-primitive-types")
                && ty.as_ref().is_some_and(|ty| ty.kind() == PRIMITIVE_TYPE)
                && child_token(&param, L_BRACK).is_none()
            {
                continue;
            }
            let (Some(first), Some(ty)) = (first_token(&param), ty) else {
                continue;
            };
            let diagnostic = Diagnostic::new(
                &META,
                first.text_range(),
                format!("parameter `{}` should be `final`", name.text()),
            );
            // A parameter the body assigns cannot simply be made final:
            // the code would no longer compile.
            if assigns(&body, name.text()) {
                out.push(diagnostic);
                continue;
            }
            // After any annotations, before the type.
            let at = ty.text_range().start();
            out.push(diagnostic.with_fix("add `final`", vec![Edit::insert(at, "final ")]));
        }
    }
}

/// Whether anything in `body` assigns to, increments or decrements a
/// variable called `name`. A local variable of the same name counts too:
/// the fix is only offered where it is certain to be safe.
fn assigns(body: &SyntaxNode, name: &str) -> bool {
    body.descendants().any(|node| {
        let target = match node.kind() {
            ASSIGN_EXPR => node.children().next(),
            PREFIX_EXPR | POSTFIX_EXPR if matches!(ast::operator(&node).as_str(), "++" | "--") => {
                node.children().next()
            }
            _ => None,
        };
        target.is_some_and(|target| ast::compact(&ast::unparenthesized(&target)) == name)
    })
}
