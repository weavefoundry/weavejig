//! Lambdas that only call a method.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Method, Type, Types};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast, classes};

/// `s -> s.length()` is `String::length`, and `s -> parse(s)` is
/// `this::parse`.
pub(crate) struct LambdaCanBeMethodReference;

static META: RuleMeta = RuleMeta::new(
    "lambda-can-be-method-reference",
    "a lambda that only calls a method should be a method reference",
)
.pmd("codestyle", "LambdaCanBeMethodReference")
.fixable()
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-if-may-npe",
        default: OptionDefault::Bool(false),
        help: "allow lambdas that call a method on something that may be null: the reference would fail right there, the lambda when it is run",
    },
    OptionSpec {
        name: "ignore-if-receiver-is-method",
        default: OptionDefault::Bool(true),
        help: "allow lambdas that call a method on the result of another: the reference would call that other method only once",
    },
]);

/// What a call is made on.
#[derive(PartialEq)]
enum Receiver {
    /// Nothing: a method of the class around the lambda, or an imported one.
    None,
    /// A class, `this`, or something else that is there for certain.
    Fixed,
    /// The first parameter of the lambda.
    Parameter,
    /// The result of a call.
    Call,
    /// Something that may be null, or change.
    Other,
}

/// The call that a lambda consists of.
fn only_call(lambda: &SyntaxNode) -> Option<SyntaxNode> {
    let body = ast::unparenthesized(&lambda.children().last()?);
    let call = match body.kind() {
        BLOCK => match &ast::statements(&body)[..] {
            [statement] if statement.kind() == RETURN_STMT => {
                ast::unparenthesized(&statement.children().next()?)
            }
            _ => return None,
        },
        _ => body,
    };
    (call.kind() == METHOD_CALL).then_some(call)
}

fn is_name(expr: &SyntaxNode, name: &str) -> bool {
    let expr = ast::unparenthesized(expr);
    expr.kind() == NAME_EXPR && ast::name_text(&expr) == name
}

fn receiver_of(types: &Types, call: &SyntaxNode, params: &[String]) -> Option<Receiver> {
    let Some(receiver) = ast::receiver(call) else {
        return Some(Receiver::None);
    };
    let receiver = ast::unparenthesized(&receiver);
    if params
        .first()
        .is_some_and(|param| is_name(&receiver, param))
    {
        return Some(Receiver::Parameter);
    }
    // What depends on the parameters cannot be there before them, and a
    // new object would become the same one each time.
    let depends = receiver.descendants().any(|node| match node.kind() {
        NEW_EXPR => true,
        NAME_EXPR => params.contains(&ast::name_text(&node)),
        _ => false,
    });
    if depends {
        return None;
    }
    Some(match receiver.kind() {
        THIS_EXPR | SUPER_EXPR | LITERAL | CLASS_LITERAL => Receiver::Fixed,
        METHOD_CALL => Receiver::Call,
        _ if types.class_named(&receiver).is_some() => Receiver::Fixed,
        _ => Receiver::Other,
    })
}

/// The class to name before `::` for a type, if its simple name means that
/// class where the lambda is.
fn class_name<'a>(types: &Types, lambda: &SyntaxNode, class: &'a str) -> Option<&'a str> {
    let simple = classes::simple_name(class);
    let named = types.named(lambda, simple);
    named.is_class(class).then_some(simple)
}

/// The class around a lambda, which its `this` is an object of.
fn class_around(types: &Types, lambda: &SyntaxNode) -> Option<Type> {
    ast::enclosing_type(lambda).map(|class| types.declared_by(&class))
}

/// What the reference would be, and whether it does the same as the lambda
/// for certain.
fn reference(
    types: &Types,
    lambda: &SyntaxNode,
    call: &SyntaxNode,
    receiver: &Receiver,
    method: &Method,
) -> Option<(String, bool)> {
    let around = class_around(types, lambda)?;
    // A reference to a static method has to name its class.
    let is_through_object = method.is_static
        && *receiver != Receiver::None
        && ast::receiver(call).is_some_and(|receiver| types.class_named(&receiver).is_none());
    let (prefix, class) = match receiver {
        Receiver::None | Receiver::Fixed
            if method.is_static && (*receiver == Receiver::None || is_through_object) =>
        {
            let class = Type::class(&method.owner);
            let name = class_name(types, lambda, &method.owner);
            let is_named = name.is_some();
            let written = name.unwrap_or(classes::simple_name(&method.owner));
            (written.to_string(), is_named.then_some(class))
        }
        // In a nested class, it may be a method of the class around that.
        Receiver::None => {
            let is_own = types.is_a(&around, &method.owner);
            let outer = classes::simple_name(&method.owner);
            match is_own {
                true => ("this".to_string(), Some(around)),
                false => (format!("{outer}.this"), None),
            }
        }
        Receiver::Parameter => {
            let class = types.of(&ast::receiver(call)?);
            let name = class
                .class_name()
                .and_then(|class| class_name(types, lambda, class));
            let is_named = name.is_some();
            let written = match name {
                Some(name) => name.to_string(),
                None => class.erased().to_string(),
            };
            (written, is_named.then_some(class))
        }
        Receiver::Fixed => {
            let receiver = ast::receiver(call)?;
            let class = match receiver.kind() {
                SUPER_EXPR => None,
                _ => types
                    .class_named(&receiver)
                    .or_else(|| Some(types.of(&receiver))),
            };
            (ast::unparenthesized(&receiver).text().to_string(), class)
        }
        Receiver::Call | Receiver::Other => (
            ast::unparenthesized(&ast::receiver(call)?)
                .text()
                .to_string(),
            None,
        ),
    };
    // Where a name has several methods, the compiler can tell less from a
    // reference than from a lambda, and may not know what to do.
    let is_only_one = class.is_some_and(|class| {
        types.is_known_throughout(&class) && types.methods(&class, &method.name).len() == 1
    });
    let is_same = is_only_one
        // The object that is a parameter would be one too many.
        && !(is_through_object && *receiver == Receiver::Parameter)
        && !method.is_varargs
        && &*method.name != "getClass"
        && child_node(call, TYPE_ARGS).is_none()
        // The types of the parameters may be what others are inferred from.
        && !lambda
            .descendants()
            .any(|node| node.kind() == PARAM && ast::declared_type(&node).is_some())
        && !lambda
            .descendants_with_tokens()
            .any(|element| element.kind().is_comment());
    Some((format!("{prefix}::{}", method.name), is_same))
}

impl Rule for LambdaCanBeMethodReference {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LAMBDA_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(call) = only_call(node) else { return };
        let bare = node.children().filter(|child| child.kind() == PARAM);
        let params: Vec<String> = ast::params(node)
            .into_iter()
            .chain(bare)
            .map(|param| ast::name_text(&param))
            .collect();
        let types = ctx.types();
        let Some(receiver) = receiver_of(types, &call, &params) else {
            return;
        };
        let is_allowed = match receiver {
            Receiver::Call => {
                ctx.options.bool("ignore-if-receiver-is-method")
                    || ctx.options.bool("ignore-if-may-npe")
            }
            Receiver::Other => ctx.options.bool("ignore-if-may-npe"),
            _ => false,
        };
        // The parameters have to be passed on as they are.
        let passed = &params[usize::from(receiver == Receiver::Parameter)..];
        let args = ast::call(&call).map_or_else(Vec::new, |(_, list)| ast::arguments(&list));
        let is_passed_on = args.len() == passed.len()
            && args
                .iter()
                .zip(passed)
                .all(|(arg, name)| is_name(arg, name));
        if is_allowed || !is_passed_on {
            return;
        }
        let Some(found) = types.resolve(&call, false) else {
            return;
        };
        // Without its interface, there is no telling whether a reference
        // would do.
        if types.function(&types.lambda_target(node)).is_none() {
            return;
        }
        let Some((reference, is_same)) = reference(types, node, &call, &receiver, &found.method)
        else {
            return;
        };
        let diagnostic = Diagnostic::new(
            &META,
            node.text_range(),
            format!("this lambda can be written as `{reference}`"),
        );
        out.push(if is_same && found.is_certain {
            let edit = Edit::replace(node.text_range(), reference);
            diagnostic.with_fix("use a method reference", vec![edit])
        } else {
            diagnostic
        });
    }
}
