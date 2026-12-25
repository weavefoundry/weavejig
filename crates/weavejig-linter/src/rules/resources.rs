//! Resources that may never be closed.

use std::cell::RefCell;
use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextSize, WalkEvent, child_node};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, flow, scope, usages};

/// A stream or connection that is not closed when something goes wrong
/// keeps a file or socket open until the garbage collector finds it. What
/// opens one has to close it in a `finally`, or a `try` with resources, or
/// pass it on to its caller.
pub(crate) struct CloseResource;

static META: RuleMeta = RuleMeta::new(
    "close-resource",
    "resources should be closed in a `finally` block, or by a `try` with resources",
)
.pmd("errorprone", "CloseResource")
.opt_in()
.options(&[
    OptionSpec {
        name: "types",
        default: OptionDefault::List(&[
            "java.lang.AutoCloseable",
            "java.sql.Connection",
            "java.sql.Statement",
            "java.sql.ResultSet",
        ]),
        help: "the classes whose objects have to be closed; their subclasses count too",
    },
    OptionSpec {
        name: "allowed-resource-types",
        default: OptionDefault::List(&[
            "java.io.ByteArrayOutputStream",
            "java.io.ByteArrayInputStream",
            "java.io.StringWriter",
            "java.io.CharArrayWriter",
            "java.util.stream.Stream",
            "java.util.stream.IntStream",
            "java.util.stream.LongStream",
            "java.util.stream.DoubleStream",
        ]),
        help: "the classes that need not be closed, nor what is made around one",
    },
    OptionSpec {
        name: "allowed-resource-method-patterns",
        default: OptionDefault::List(&[
            "javax.servlet.ServletRequest#getReader()",
            "javax.servlet.ServletResponse#getWriter()",
            "javax.servlet.ServletResponse#getOutputStream()",
            "jakarta.servlet.ServletRequest#getReader()",
            "jakarta.servlet.ServletResponse#getWriter()",
            "jakarta.servlet.ServletResponse#getOutputStream()",
            "org.mockito.Mockito#mock(_*)",
        ]),
        help: "methods whose results others close, as `package.Class#method(_*)`; `_` stands for any class",
    },
    OptionSpec {
        name: "close-targets",
        default: OptionDefault::List(&[]),
        help: "the names of methods that close what they are given",
    },
    OptionSpec {
        name: "close-as-default-target",
        default: OptionDefault::Bool(true),
        help: "take every method called `close` to close what it is given",
    },
]);

/// The expressions whose value an expression may be, or be made around:
/// for `(A) x` it is `x`, for `new B(x, y)` it is the call, `x` and `y`.
/// Each comes with whether something is made around it.
fn for_carried(expr: &SyntaxNode, is_wrapped: bool, found: &mut Vec<(SyntaxNode, bool)>) {
    let inner = match expr.kind() {
        PAREN_EXPR | CAST_EXPR => expr.children().last().into_iter().collect(),
        CONDITIONAL_EXPR => expr.children().skip(1).collect(),
        METHOD_CALL | NEW_EXPR => {
            found.push((expr.clone(), is_wrapped));
            let args = child_node(expr, ARG_LIST).map(|list| ast::arguments(&list));
            for arg in args.unwrap_or_default() {
                for_carried(&arg, true, found);
            }
            return;
        }
        _ => {
            found.push((expr.clone(), is_wrapped));
            return;
        }
    };
    let inner: Vec<SyntaxNode> = inner;
    for part in inner {
        for_carried(&part, is_wrapped, found);
    }
}

/// The innermost expression or statement around `usage` that is not one it
/// is handed through, as [`for_carried`] goes the other way.
fn carried_to(usage: &SyntaxNode) -> Option<SyntaxNode> {
    let mut inner = usage.clone();
    loop {
        let parent = inner.parent()?;
        let is_passed_on = match parent.kind() {
            PAREN_EXPR | CAST_EXPR | ARG_LIST | ARRAY_INIT => true,
            ARRAY_CREATION_EXPR => inner.kind() == ARRAY_INIT,
            CONDITIONAL_EXPR => parent.children().next().as_ref() != Some(&inner),
            METHOD_CALL | NEW_EXPR => inner.kind() == ARG_LIST,
            _ => false,
        };
        if !is_passed_on {
            return Some(parent);
        }
        inner = parent;
    }
}

struct Checker<'a, 'b> {
    ctx: &'a Context<'b>,
    types: &'a Types,
    names: usages::Names,
    /// Where the statements are that may go wrong, by the block they are in:
    /// a long method may open many resources before it closes them.
    failing: RefCell<HashMap<SyntaxNode, Vec<TextSize>>>,
}

impl Checker<'_, '_> {
    fn is_listed(&self, option: &str, ty: &Type) -> bool {
        let listed = self.ctx.options.list(option);
        ty.class_name()
            .is_some_and(|name| listed.iter().any(|class| class == name))
    }

    /// Whether objects of a type have to be closed; `None` if not enough is
    /// known about it.
    fn has_to_be_closed(&self, ty: &Type) -> Option<bool> {
        let classes = self.ctx.options.list("types");
        if classes.iter().any(|class| self.types.is_a(ty, class)) {
            return Some(true);
        }
        self.types.is_known_throughout(ty).then_some(false)
    }

    /// Whether a call is one of the `allowed-resource-method-patterns`.
    fn is_allowed_call(&self, call: &SyntaxNode) -> bool {
        let root = self.ctx.root;
        let Some((name, _)) = ast::call(call).filter(|_| call.kind() == METHOD_CALL) else {
            return false;
        };
        let patterns = self.ctx.options.list("allowed-resource-method-patterns");
        let mut named = patterns.iter().filter_map(|pattern| {
            let (class, method) = pattern.split_once('#')?;
            let method = method.split('(').next()?;
            (method == "_" || method == name.text()).then_some(class)
        });
        let written = match ast::receiver(call) {
            Some(receiver) => scope::evident_type(&receiver)
                .unwrap_or_else(|| ast::compact(&ast::unparenthesized(&receiver))),
            None => ast::enclosing_type(call).map_or_else(String::new, |ty| ast::name_text(&ty)),
        };
        named.any(|class| {
            // The interfaces for HTTP extend the general ones.
            let for_http = class.replace(".servlet.Servlet", ".servlet.http.HttpServlet");
            let imported = format!("{class}.{}", name.text());
            class == "_"
                || classes::refers_to(root, &written, class)
                || classes::refers_to(root, &written, &for_http)
                || classes::simple_name(class) == written && !class.contains('.')
                || ast::receiver(call).is_none()
                    && ast::imports(root).iter().any(|(_, import)| {
                        import.is_static
                            && import.name == if import.is_wildcard { class } else { &imported }
                    })
        })
    }

    /// Whether a value is a resource that need not be closed, or is made
    /// around one.
    fn is_allowed(&self, value: &SyntaxNode) -> bool {
        let listed = |ty: &Type| self.is_listed("allowed-resource-types", ty);
        if listed(&self.types.of(value)) {
            return true;
        }
        value.descendants().any(|part| match part.kind() {
            NEW_EXPR => {
                listed(&self.types.of(&part))
                    || child_node(&part, ARG_LIST).is_some_and(|list| {
                        ast::arguments(&list)
                            .iter()
                            .any(|arg| listed(&self.types.of(arg)))
                    })
            }
            METHOD_CALL => self.is_allowed_call(&part),
            _ => false,
        })
    }

    /// The declaration of the variable that an expression is the name of.
    fn variable(&self, expr: &SyntaxNode) -> Option<SyntaxNode> {
        let name = ast::name(expr).filter(|_| expr.kind() == NAME_EXPR)?;
        self.types.variable(expr, name.text())?.node
    }

    /// Whether a value comes from outside the method: it is a parameter, or
    /// made around one.
    fn is_from_caller(&self, carried: &[(SyntaxNode, bool)], method: &SyntaxNode) -> bool {
        carried.iter().any(|(expr, is_wrapped)| {
            self.variable(expr).is_some_and(|declared| {
                declared.kind() == PARAM
                    && declared.ancestors().nth(2).as_ref() == Some(method)
                    && (!is_wrapped || self.has_to_be_closed(&self.types.of(expr)) != Some(false))
            })
        })
    }

    /// Whether a call closes the variable that `usage` names.
    fn closes(&self, call: &SyntaxNode, usage: &SyntaxNode) -> bool {
        let Some((name, list)) = ast::call(call).filter(|_| call.kind() == METHOD_CALL) else {
            return false;
        };
        let is_it = |expr: &SyntaxNode| ast::unparenthesized(expr) == *usage;
        let options = self.ctx.options;
        let is_target = options.bool("close-as-default-target") && name.text() == "close"
            || options
                .list("close-targets")
                .iter()
                .any(|target| classes::simple_name(target) == name.text());
        let position = ast::arguments(&list).iter().position(is_it);
        match position {
            Some(_) if is_target => true,
            Some(index) => self.is_closed_by_callee(call, index),
            None => {
                name.text() == "close"
                    && options.bool("close-as-default-target")
                    && ast::receiver(call).is_some_and(|receiver| is_it(&receiver))
            }
        }
    }

    /// Whether a method of the file closes the parameter it gets as
    /// argument `index`.
    fn is_closed_by_callee(&self, call: &SyntaxNode, index: usize) -> bool {
        let method = self
            .types
            .resolve(call, false)
            .and_then(|found| found.method.node.clone());
        let Some(param) = method.and_then(|method| ast::params(&method).into_iter().nth(index))
        else {
            return false;
        };
        self.names.uses(&param).any(|usage| {
            usage.parent().is_some_and(|call| {
                ast::call(&call).is_some_and(|(name, _)| name.text() == "close")
                    && ast::receiver(&call).as_ref() == Some(usage)
            })
        })
    }

    /// The call that closes a variable, if `usage` is a part of one.
    fn closing_call(&self, usage: &SyntaxNode) -> Option<SyntaxNode> {
        let call = usage
            .ancestors()
            .skip(1)
            .find(|node| !matches!(node.kind(), PAREN_EXPR | ARG_LIST))?;
        self.closes(&call, usage).then_some(call)
    }

    /// Whether something may go wrong between a declaration and a later `try`
    /// next to it.
    fn may_fail_between(&self, declaration: &SyntaxNode, statement: &SyntaxNode) -> bool {
        let Some(block) = declaration
            .parent()
            .filter(|block| statement.parent().as_ref() == Some(block))
        else {
            return false;
        };
        let find = || {
            let failing = block.children().filter(|statement| !prepares(statement));
            failing.map(|node| node.text_range().start()).collect()
        };
        let mut cache = self.failing.borrow_mut();
        let failing = cache.entry(block.clone()).or_insert_with(find);
        let next = failing.partition_point(|at| *at < declaration.text_range().end());
        failing
            .get(next)
            .is_some_and(|at| *at < statement.text_range().start())
    }

    /// Whether a use of a variable is where it is closed for certain, or
    /// where it, or a part of it, may be handed to the caller.
    fn is_taken_care_of(&self, declaration: &SyntaxNode, opened: bool, usage: &SyntaxNode) -> bool {
        // A `finally` closes what was opened before its `try`, not in it.
        let reaches = |statement: &SyntaxNode| {
            declaration.text_range().end() <= statement.text_range().start()
                && !(opened && self.may_fail_between(declaration, statement))
        };
        let within = || {
            usage
                .ancestors()
                .take_while(|node| !matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY))
        };
        // The result of a method called on it is not the resource.
        let is_called_on = usage
            .parent()
            .is_some_and(|parent| parent.kind() == METHOD_CALL);
        if !is_called_on && within().any(|node| node.kind() == RETURN_STMT) {
            return true;
        }
        let is_in_header = within().any(|node| {
            node.kind() == RESOURCE_LIST
                && node.parent().is_some_and(|statement| reaches(&statement))
        });
        is_in_header
            || within().any(|node| {
                node.kind() == FINALLY_CLAUSE
                    && node.parent().is_some_and(|statement| reaches(&statement))
            }) && self
                .closing_call(usage)
                .is_some_and(|call| is_certain(&call, usage))
    }

    /// The first assignment that makes a variable forget a resource which
    /// was not closed before.
    fn lost_by(&self, variable: &SyntaxNode, is_open: bool) -> Option<SyntaxNode> {
        let mut opened_in: Option<SyntaxNode> = None;
        for usage in self.names.uses(variable) {
            if self.closing_call(usage).is_some() {
                return None;
            }
            let Some(statement) = assignment_to(usage) else {
                continue;
            };
            let value = statement.children().next()?.children().last()?;
            let keeps_it = usages::uses(&value, variable);
            let is_after_other = opened_in
                .as_ref()
                .is_some_and(|block| usage.ancestors().any(|node| node == *block));
            if is_for_none(&statement, usage) {
                continue;
            }
            if (is_open || is_after_other) && keeps_it.is_empty() {
                return Some(statement);
            }
            opened_in =
                opened_in.or_else(|| statement.parent().filter(|node| node.kind() == BLOCK));
        }
        None
    }

    /// Checks one local variable of a method.
    fn check(&self, method: &SyntaxNode, variable: &SyntaxNode, out: &mut Vec<Diagnostic>) {
        let (Some(name), Some(declaration)) = (ast::name(variable), variable.parent()) else {
            return;
        };
        let ty = self.types.variable_type(variable);
        let value = flow::initializer(variable);
        // The value may say more than the declared type does.
        let is_resource = |ty: &Type| self.has_to_be_closed(ty) == Some(true);
        let is_opened = value.as_ref().is_some_and(|value| {
            matches!(value.kind(), NEW_EXPR | NAME_EXPR) && is_resource(&self.types.of(value))
        });
        if !is_resource(&ty) && !is_opened {
            return;
        }
        let mut carried = Vec::new();
        if let Some(value) = &value {
            for_carried(value, false, &mut carried);
        }
        let around = carried.iter().find(|(expr, _)| {
            self.variable(expr)
                .is_some_and(|declared| declared.kind() == RESOURCE)
        });
        if let Some((resource, _)) = around {
            out.push(Diagnostic::new(
                &META,
                name.text_range(),
                format!(
                    "`{}` is made around `{}`: declare it in the `try` too",
                    name.text(),
                    ast::name_text(resource)
                ),
            ));
            return;
        }
        let mut assigned = self
            .names
            .uses(variable)
            .filter_map(|usage| assignment_to(usage)?.children().next()?.children().last());
        if self.is_listed("allowed-resource-types", &ty)
            || value.as_ref().is_some_and(|value| self.is_allowed(value))
            || assigned.any(|value| self.is_allowed(&value))
        {
            return;
        }
        let is_null = value.as_ref().is_some_and(Types::is_null);
        let is_safe = self
            .names
            .uses(variable)
            .any(|usage| self.is_taken_care_of(&declaration, !is_null, usage));
        if !is_safe && !self.is_from_caller(&carried, method) {
            out.push(Diagnostic::new(
                &META,
                name.text_range(),
                format!("`{}` may never be closed", name.text()),
            ));
        } else if is_safe
            && let Some(statement) = self.lost_by(variable, value.is_some() && !is_null)
        {
            out.push(Diagnostic::new(
                &META,
                statement.text_range(),
                format!(
                    "this replaces what `{}` was, which is not closed",
                    name.text()
                ),
            ));
        }
    }
}

/// The statement that does nothing but to give a variable another value.
fn assignment_to(usage: &SyntaxNode) -> Option<SyntaxNode> {
    let assignment = usage.parent()?;
    let is_target = assignment.kind() == ASSIGN_EXPR
        && assignment.children().next().as_ref() == Some(usage)
        && ast::operator(&assignment) == "=";
    assignment
        .parent()
        .filter(|statement| is_target && statement.kind() == EXPR_STMT)
}

/// Whether an assignment is for when there is no resource yet:
/// `if (in == null) { in = open(); }`.
fn is_for_none(statement: &SyntaxNode, usage: &SyntaxNode) -> bool {
    let block = statement.parent().filter(|parent| parent.kind() == BLOCK);
    let branch = block.unwrap_or_else(|| statement.clone());
    let Some(around) = branch.parent().filter(|node| node.kind() == IF_STMT) else {
        return false;
    };
    let mut parts = around.children();
    let (Some(condition), Some(then)) = (parts.next(), parts.next()) else {
        return false;
    };
    let condition = ast::unparenthesized(&condition);
    let name = ast::name_text(usage);
    then == branch
        && condition.kind() == BINARY_EXPR
        && ast::operator(&condition) == "=="
        && condition.children().any(|side| Types::is_null(&side))
        && condition
            .children()
            .any(|side| side.kind() == NAME_EXPR && ast::name_text(&side) == name)
}

/// Whether nothing but whether there is a resource decides over a call that
/// closes it. What is given a resource to close is taken to know when.
fn is_certain(call: &SyntaxNode, usage: &SyntaxNode) -> bool {
    if carried_to(usage).as_ref() != Some(call) {
        return true;
    }
    let name = ast::name_text(usage);
    let around = call
        .ancestors()
        .take_while(|node| !matches!(node.kind(), FINALLY_CLAUSE | METHOD_DECL))
        .find(|node| node.kind() == IF_STMT);
    let Some(condition) = around.and_then(|around| around.children().next()) else {
        return true;
    };
    let condition = ast::unparenthesized(&condition);
    let operands: Vec<SyntaxNode> = match condition.kind() {
        BINARY_EXPR if ast::operator(&condition) == "!=" => condition.children().collect(),
        METHOD_CALL => match ast::call(&condition) {
            Some((method, list)) if method.text() == "nonNull" => {
                return ast::arguments(&list)
                    .iter()
                    .any(|arg| arg.kind() == NAME_EXPR && ast::name_text(arg) == name);
            }
            _ => return false,
        },
        _ => return false,
    };
    operands.iter().any(Types::is_null)
        && operands
            .iter()
            .any(|part| part.kind() == NAME_EXPR && ast::name_text(part) == name)
}

/// Whether a statement only prepares something, with an assignment or a
/// declaration in it, and is taken to be safe.
fn prepares(statement: &SyntaxNode) -> bool {
    let mut nodes = statement.preorder();
    while let Some(event) = nodes.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        match node.kind() {
            ASSIGN_EXPR | LOCAL_VAR_DECL | RESOURCE => return true,
            LAMBDA_EXPR => nodes.skip_subtree(),
            _ => {}
        }
    }
    false
}

impl Rule for CloseResource {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let checker = Checker {
            ctx,
            types: ctx.types(),
            names: usages::Names::of(ctx.root),
            failing: RefCell::default(),
        };
        let variables = ctx.root.descendants().filter(|node| {
            node.kind() == VARIABLE_DECLARATOR
                && node
                    .parent()
                    .is_some_and(|parent| parent.kind() == LOCAL_VAR_DECL)
        });
        for variable in variables {
            // What a lambda opens is not looked at, nor the constructor of a
            // record without a list of parameters, whose variables they are.
            let around = variable.ancestors().find(|node| {
                matches!(
                    node.kind(),
                    LAMBDA_EXPR | CLASS_BODY | METHOD_DECL | CONSTRUCTOR_DECL
                )
            });
            let has_params = |node: &SyntaxNode| child_node(node, PARAM_LIST).is_some();
            if let Some(method) = around.filter(has_params) {
                checker.check(&method, &variable, out);
            }
        }
    }
}
