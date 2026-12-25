//! `new ArrayList<>()`: type arguments that do not have to be written.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use crate::types::{Type, Types, whole_value};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// Where the type of a new object is said to the left of the `=` already,
/// or follows from what a method takes, `<>` stands for the type arguments.
pub(crate) struct UseDiamondOperator;

static META: RuleMeta = RuleMeta::new(
    "use-diamond-operator",
    "type arguments of `new` that can be inferred should be left out with `<>`",
)
.pmd("codestyle", "UseDiamondOperator")
.fixable()
.opt_in();

/// Whether the compiler has something to go by where `new` stands: a type
/// that is wanted there. The type of an operand or of the receiver of a call
/// comes from the expression alone.
fn is_inferred(types: &Types, new: &SyntaxNode) -> bool {
    let value = whole_value(new);
    let Some(parent) = value.parent() else {
        return false;
    };
    match parent.kind() {
        ARG_LIST => is_argument(types, &value, &parent),
        ARRAY_INIT => true,
        // Of a cast, what is wanted is written twice.
        CAST_EXPR => false,
        RETURN_STMT => match returning_from(&parent) {
            Some(lambda) => is_lambda_result(types, &lambda),
            None => true,
        },
        LAMBDA_EXPR => is_lambda_result(types, &parent),
        _ => types.target(new).is_some(),
    }
}

/// The lambda that a `return` returns from, if it is not a method.
fn returning_from(statement: &SyntaxNode) -> Option<SyntaxNode> {
    statement
        .ancestors()
        .find(|node| matches!(node.kind(), LAMBDA_EXPR | METHOD_DECL | CLASS_BODY))
        .filter(|node| node.kind() == LAMBDA_EXPR)
}

/// Whether the method that `arg` is passed to is known, and takes it by a
/// parameter that `<>` leaves something to go by.
fn is_argument(types: &Types, arg: &SyntaxNode, args: &SyntaxNode) -> bool {
    let index = args.children().position(|other| other == *arg);
    let found = args.parent().and_then(|call| types.resolve(&call, false));
    index
        .zip(found)
        .is_some_and(|(index, found)| !found.is_recursive(index))
}

/// Whether what a lambda returns is known from the method that the lambda
/// is an argument of, and not the other way around.
fn is_lambda_result(types: &Types, lambda: &SyntaxNode) -> bool {
    let value = whole_value(lambda);
    let Some(args) = value.parent().filter(|parent| parent.kind() == ARG_LIST) else {
        return false;
    };
    let index = args.children().position(|other| other == value);
    let found = args.parent().and_then(|call| types.resolve(&call, false));
    index
        .zip(found)
        .and_then(|(index, found)| types.function(&found.declared_param(index)?))
        .is_some_and(|function| function.returns.is_known())
}

impl Rule for UseDiamondOperator {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[NEW_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if child_node(node, TYPE_ARGS).is_some() {
            return;
        }
        let Some(written) = ast::declared_type(node) else {
            return;
        };
        let args = written.children().filter(|child| child.kind() == TYPE_ARGS);
        let args = args.last();
        // `<>` is there already.
        if args
            .as_ref()
            .is_some_and(|args| args.children().next().is_none())
        {
            return;
        }
        let types = ctx.types();
        let ty = types.written(&written);
        let count = types.param_count(&ty);
        // A class of another file has as many as are written.
        let is_foreign = count == 0 && !types.is_declared(&ty) && args.is_some();
        if count == 0 && !is_foreign
            || !is_foreign && args.is_some() && ty.args().len() != count
            || !is_inferred(types, node)
        {
            return;
        }
        let is_anonymous = child_node(node, CLASS_BODY).is_some();
        // The methods of an anonymous class are written for the type
        // arguments it has, so they have to come out the same.
        if is_anonymous && args.is_some() {
            let is_same = if is_foreign {
                let wanted = types.target(node);
                wanted.is_some_and(|wanted| ty.args().iter().all(|arg| wanted.args().contains(arg)))
            } else {
                types.diamond(node).as_ref() == Some(&ty)
            };
            if !is_same {
                return;
            }
        }
        let (range, message) = match &args {
            Some(args) => (
                args.text_range(),
                "these type arguments are inferred; write `<>`",
            ),
            None => (
                written.text_range(),
                "a raw type; with `<>`, its type arguments are inferred",
            ),
        };
        let diagnostic = Diagnostic::new(&META, range, message);
        let is_safe = !is_anonymous
            && is_same_with_diamond(types, node, &ty, args.is_some())
            && !(args.is_none() && may_be_inherited(types, node, &ty))
            && !has_nested_wildcard(types, node)
            && !(is_foreign && may_be_ambiguous(types, node));
        out.push(if is_safe {
            let edit = match &args {
                Some(args) => Edit::replace(args.text_range(), "<>"),
                None => Edit::insert(written.text_range().end(), "<>"),
            };
            diagnostic.with_fix("use `<>`", vec![edit])
        } else {
            diagnostic
        });
    }
}

/// Whether a variable, field or method that the new object is for has its
/// type written out, and that type alone settles each type argument to be
/// what it is now.
fn is_same_with_diamond(types: &Types, new: &SyntaxNode, ty: &Type, has_args: bool) -> bool {
    let is_written = new.parent().is_some_and(|parent| {
        matches!(parent.kind(), VARIABLE_DECLARATOR | RETURN_STMT)
            || parent.kind() == ASSIGN_EXPR && ast::operator(&parent) == "="
    });
    if !is_written {
        return false;
    }
    let Some(target) = types.target(new) else {
        return false;
    };
    if has_args && target == *ty {
        return true;
    }
    let is_plain = target.is_known()
        && !target.args().is_empty()
        && target
            .args()
            .iter()
            .all(|arg| !matches!(arg, Type::Any | Type::Extends(_) | Type::Super(_)));
    let Some(open) = types.open(ty).filter(|_| is_plain) else {
        return false;
    };
    // Without the arguments of the constructor: they cannot say more.
    let settled = types.matched(&open, &open, &target);
    if has_args {
        settled == *ty
    } else {
        // Raw arguments would make for a warning more.
        settled.is_known()
            && child_node(new, ARG_LIST).is_some_and(|args| ast::arguments(&args).is_empty())
    }
}

/// Whether the name of the class `ty`, as written at `site`, may stand for
/// another: one that a class around inherits from a file that is not known.
fn may_be_inherited(types: &Types, site: &SyntaxNode, ty: &Type) -> bool {
    site.ancestors()
        .filter(|scope| scope.kind().is_type_decl())
        .map(|scope| types.class_of(&scope))
        .take_while(|around| match (around.class_name(), ty.class_name()) {
            (Some(around), Some(name)) => name.rsplit_once('.').is_none_or(|(of, _)| of != around),
            _ => true,
        })
        .any(|around| {
            types
                .hierarchy(&around)
                .iter()
                .any(|ty| !types.is_declared(ty))
        })
}

/// Whether the constructor takes something like `List<Predicate<? super T>>`
/// and is given what a call returns. The compiler then has the type
/// arguments of both to find out at once, and may fail to.
fn has_nested_wildcard(types: &Types, new: &SyntaxNode) -> bool {
    let is_wildcard = |ty: &Type| matches!(ty, Type::Extends(_) | Type::Super(_));
    let is_nested = |ty: &Type| {
        ty.args()
            .iter()
            .any(|arg| arg.args().iter().any(is_wildcard))
    };
    let (Some(args), Some(found)) = (child_node(new, ARG_LIST), types.resolve(new, false)) else {
        return false;
    };
    ast::arguments(&args)
        .iter()
        .enumerate()
        .any(|(index, arg)| {
            ast::unparenthesized(arg).kind() == METHOD_CALL
                && found.declared_param(index).is_some_and(|ty| is_nested(&ty))
        })
}

/// Whether a class that is not known is given one argument with type
/// arguments, and another that has some or may. If it has constructors for
/// both `T` and `Literal<T>`, only the written type arguments tell which of
/// them a `Literal<String>` is for.
fn may_be_ambiguous(types: &Types, new: &SyntaxNode) -> bool {
    let args = child_node(new, ARG_LIST).map_or_else(Vec::new, |args| ast::arguments(&args));
    let given: Vec<Type> = args.iter().map(|arg| types.of(arg)).collect();
    let is_generic = |ty: &Type| !ty.args().is_empty();
    let may_be_generic = |ty: &&Type| is_generic(ty) || !ty.is_known();
    given.iter().any(is_generic) && given.iter().filter(may_be_generic).count() > 1
}
