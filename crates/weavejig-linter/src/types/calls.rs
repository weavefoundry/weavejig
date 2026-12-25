//! Which method a call invokes, and what it returns.

use std::collections::HashMap;
use std::rc::Rc;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node, child_token, significant_children};

use super::{Answer, Call, Method, Type, Types, jdk, key};
use crate::ast;

/// How far an argument may be converted: not from or to a box, or that too,
/// or that and gathered into an array.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Strict,
    Loose,
    Varargs,
}

/// The primitive types each can be widened to.
fn widens(from: &str, to: &str) -> bool {
    const ORDER: [&str; 6] = ["byte", "short", "int", "long", "float", "double"];
    let rank = |name: &str| ORDER.iter().position(|other| *other == name);
    match (from, to) {
        _ if from == to => true,
        ("char", _) => rank(to) >= rank("int"),
        _ => matches!((rank(from), rank(to)), (Some(from), Some(to)) if from < to),
    }
}

/// What a lambda's body gives back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Value,
    Nothing,
    /// A call or assignment, whose value may be ignored; or a block that
    /// only throws.
    Either,
}

fn body_kind(lambda: &SyntaxNode) -> Body {
    let Some(body) = lambda.children().last() else {
        return Body::Either;
    };
    if body.kind() != BLOCK {
        return match ast::unparenthesized(&body).kind() {
            METHOD_CALL | ASSIGN_EXPR | POSTFIX_EXPR | NEW_EXPR => Body::Either,
            PREFIX_EXPR if matches!(ast::operator(&body).as_str(), "++" | "--") => Body::Either,
            _ => Body::Value,
        };
    }
    if !returned_by(&body).is_empty() {
        return Body::Value;
    }
    match ast::statements(&body).last().map(SyntaxNode::kind) {
        Some(THROW_STMT | WHILE_STMT) => Body::Either,
        _ => Body::Nothing,
    }
}

/// The expressions that the `return` statements of a body return, without
/// those of lambdas and classes inside it.
fn returned_by(body: &SyntaxNode) -> Vec<SyntaxNode> {
    body.descendants()
        .filter(|node| node.kind() == RETURN_STMT)
        .filter(|statement| {
            statement
                .ancestors()
                .take_while(|node| node != body)
                .all(|node| !matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY))
        })
        .filter_map(|statement| statement.children().next())
        .collect()
}

/// What stands for the type parameters of a method being called.
type Inferred = HashMap<Rc<str>, Type>;

fn fill_inferred(ty: &Type, inferred: &Inferred) -> Type {
    if inferred.is_empty() {
        return ty.clone();
    }
    ty.map(&|part| match part {
        Type::Infer(name) => inferred.get(name).cloned(),
        _ => None,
    })
}

impl Types {
    // --- Subtypes ----------------------------------------------------------------

    /// Whether every `a` is a `b`, type arguments aside.
    pub(crate) fn is_subtype(&self, a: &Type, b: &Type) -> Answer {
        match (a, b) {
            _ if a == b => Some(true),
            (Type::Unknown | Type::Infer(_), _) | (_, Type::Unknown) => None,
            (_, Type::Infer(_)) => Some(!a.is_primitive()),
            (Type::Primitive(a), Type::Primitive(b)) => Some(widens(a, b)),
            (Type::Primitive(_), _) | (_, Type::Primitive(_)) => Some(false),
            (Type::Null, _) => Some(true),
            (_, Type::Extends(b)) => self.is_subtype(a, b),
            (Type::Extends(a), _) => self.is_subtype(a, b),
            (_, Type::Any | Type::Super(_)) => Some(true),
            (_, b) if b.is_class("java.lang.Object") => Some(true),
            (Type::Array(a), Type::Array(b)) => match (&**a, &**b) {
                (Type::Primitive(a), Type::Primitive(b)) => Some(a == b),
                (a, b) => self.is_subtype(a, b),
            },
            (Type::Array(_), Type::Class(name, _)) => Some(matches!(
                &**name,
                "java.lang.Cloneable" | "java.io.Serializable"
            )),
            (Type::Class(..) | Type::Var(_), Type::Class(name, _)) => {
                let hierarchy = self.hierarchy(a);
                if hierarchy.iter().any(|ty| ty.is_class(name)) {
                    return Some(true);
                }
                let all_known = hierarchy.iter().all(|ty| self.is_declared(ty));
                (all_known && self.is_declared(b)).then_some(false)
            }
            // `T extends E`; the count is for `T extends E, E extends T`.
            (Type::Var(_), Type::Var(_)) => Some(
                std::iter::successors(Some(a.clone()), |ty| self.var_bound(ty))
                    .take(8)
                    .any(|ty| ty == *b),
            ),
            // Nothing but its own subtypes is known to be a type parameter.
            (_, Type::Var(_)) => Some(false),
            _ => Some(false),
        }
    }

    /// Whether an argument of type `arg` can be passed for `param`.
    fn converts(&self, arg: &Type, param: &Type, phase: Phase) -> Answer {
        if phase == Phase::Strict {
            // A type parameter takes objects only.
            return self.is_subtype(arg, param);
        }
        match (arg, param) {
            (Type::Primitive("void"), _) => Some(false),
            (Type::Primitive(_), Type::Primitive(_)) => self.is_subtype(arg, param),
            (Type::Primitive(_), Type::Unknown) => None,
            (Type::Primitive(_), _) => self.is_subtype(&arg.clone().boxed(), param),
            (_, Type::Primitive(to)) => match arg {
                Type::Unknown | Type::Infer(_) => None,
                _ => Some(arg.unboxed().is_some_and(|from| widens(from, to))),
            },
            _ => self.is_subtype(arg, param),
        }
    }

    /// Whether a call with these arguments may be one of `method`, which the
    /// file declares: nothing known about their types speaks against it.
    pub(crate) fn may_call(&self, method: &SyntaxNode, args: &[SyntaxNode]) -> bool {
        let params = ast::params(method);
        let is_varargs = params
            .last()
            .is_some_and(|last| child_token(last, ELLIPSIS).is_some());
        let fixed = params.len() - usize::from(is_varargs);
        if args.len() < fixed || !is_varargs && args.len() > fixed {
            return false;
        }
        // What a type parameter stands for is for the call to say.
        let open = |part: &Type| matches!(part, Type::Var(_)).then_some(Type::Unknown);
        params.iter().zip(args).take(fixed).all(|(param, arg)| {
            let param = self.variable_type(param).map(&open);
            self.converts(&self.of(arg), &param, Phase::Loose) != Some(false)
        })
    }

    // --- Methods -----------------------------------------------------------------

    /// The methods called `name` of a type, its own before inherited ones;
    /// `new` for the constructors.
    pub(crate) fn methods(&self, ty: &Type, name: &str) -> Vec<Method> {
        let question = (ty.clone(), name.to_string());
        if let Some(known) = self.inherited.borrow().get(&question) {
            return known.clone();
        }
        let methods = self.find_methods(ty, name);
        self.inherited
            .borrow_mut()
            .insert(question, methods.clone());
        methods
    }

    fn find_methods(&self, ty: &Type, name: &str) -> Vec<Method> {
        let mut methods: Vec<Method> = Vec::new();
        if let Type::Array(_) = ty {
            if name == "clone" {
                methods.push(Method {
                    name: name.into(),
                    owner: "java.lang.Object".into(),
                    since: 0,
                    is_public: true,
                    is_static: false,
                    node: None,
                    is_abstract: false,
                    is_varargs: false,
                    vars: Vec::new(),
                    params: Vec::new(),
                    returns: ty.clone(),
                });
                return methods;
            }
            return self.methods(&Type::object(), name);
        }
        for class in self.hierarchy(ty).iter() {
            for method in self.own_methods(class, Some(name)) {
                let erased = |method: &Method| -> Vec<Type> {
                    method.params.iter().map(Type::erased).collect()
                };
                let params = erased(&method);
                if !methods.iter().any(|other| erased(other) == params) {
                    methods.push(method);
                }
            }
            // Constructors are not inherited.
            if name == "new" {
                break;
            }
        }
        methods
    }

    /// The methods a type declares itself, as members of `ty`.
    fn own_methods(&self, ty: &Type, name: Option<&str>) -> Vec<Method> {
        let Type::Class(class, _) = ty else {
            return Vec::new();
        };
        let declared = match self.classes.get(class) {
            Some(node) => self.declared_methods(node, name),
            None => match jdk::class(class) {
                Some(class) => class.methods(name),
                None => return Vec::new(),
            },
        };
        if declared.is_empty() {
            return declared;
        }
        let is_raw = self.is_raw(ty);
        let args = self.arguments_of(ty);
        declared
            .into_iter()
            .map(|method| {
                // Its own type parameters are open; those of the class are
                // what `ty` has for them.
                let own: Vec<Rc<str>> = method.vars.iter().map(|(name, _)| name.clone()).collect();
                let mut method = method.map(&|part| match part {
                    Type::Var(name) if own.contains(name) => Some(Type::Infer(name.clone())),
                    Type::Var(name) => args.get(name).cloned(),
                    _ => None,
                });
                if is_raw && !method.is_static && &*method.name != "new" {
                    method.returns = match method.returns {
                        Type::Infer(_) => Type::object(),
                        returns => returns.erased(),
                    };
                }
                method
            })
            .collect()
    }

    /// The methods called `name` that a class declares, or for `new` its
    /// constructors. One table for each class: methods are asked for often.
    fn methods_called(&self, class: &SyntaxNode, name: &str) -> Vec<SyntaxNode> {
        let known = self.methods.borrow().get(&super::key(class)).cloned();
        let names = known.unwrap_or_else(|| {
            let mut names: HashMap<String, Vec<SyntaxNode>> = HashMap::new();
            for member in ast::members(class) {
                let name = match member.kind() {
                    METHOD_DECL => ast::name_text(&member),
                    CONSTRUCTOR_DECL => "new".to_string(),
                    _ => continue,
                };
                names.entry(name).or_default().push(member);
            }
            let names = Rc::new(names);
            let mut tables = self.methods.borrow_mut();
            tables.insert(super::key(class), Rc::clone(&names));
            names
        });
        names.get(name).cloned().unwrap_or_default()
    }

    fn declared_methods(&self, class: &SyntaxNode, name: Option<&str>) -> Vec<Method> {
        let mut methods = Vec::new();
        let is_interface = ast::is_interface(class);
        let owner = self.class_names.get(&key(class)).cloned();
        let owner = owner.unwrap_or_default();
        let implicit = |name: &str, params: Vec<Type>, returns: Type, is_static: bool| Method {
            name: name.into(),
            owner: owner.clone(),
            since: 0,
            is_public: true,
            is_static,
            node: None,
            is_abstract: false,
            is_varargs: false,
            vars: Vec::new(),
            params,
            returns,
        };
        let members: Vec<SyntaxNode> = match name {
            Some(name) => self.methods_called(class, name),
            None => ast::members(class)
                .into_iter()
                .filter(|member| member.kind() == METHOD_DECL)
                .collect(),
        };
        for member in members {
            let is_constructor = member.kind() == CONSTRUCTOR_DECL;
            let own_name = if is_constructor {
                "new".to_string()
            } else {
                ast::name_text(&member)
            };
            let params = if is_constructor && child_node(&member, PARAM_LIST).is_none() {
                // The compact constructor of a record.
                ast::params(class)
            } else {
                ast::params(&member)
            };
            let returns = if is_constructor {
                Type::Primitive("void")
            } else {
                self.return_type(&member)
            };
            methods.push(Method {
                owner: owner.clone(),
                since: 0,
                is_public: ast::has_modifier(&member, PUBLIC_KW)
                    || is_interface && !ast::has_modifier(&member, PRIVATE_KW),
                is_static: ast::has_modifier(&member, STATIC_KW),
                node: Some(member.clone()),
                is_abstract: ast::has_modifier(&member, ABSTRACT_KW)
                    || is_interface && ast::body(&member).is_none(),
                is_varargs: params
                    .last()
                    .is_some_and(|param| child_token(param, ELLIPSIS).is_some()),
                vars: self.declared_vars(&member),
                params: params
                    .iter()
                    .map(|param| self.variable_type(param))
                    .collect(),
                returns,
                name: own_name.into(),
            });
        }
        // What a class has without declaring it.
        match class.kind() {
            RECORD_DECL => {
                let components = ast::params(class);
                for component in &components {
                    let own = ast::name_text(component);
                    if name.is_none_or(|name| name == own)
                        && !methods
                            .iter()
                            .any(|m| *m.name == *own && m.params.is_empty())
                    {
                        methods.push(implicit(
                            &own,
                            Vec::new(),
                            self.variable_type(component),
                            false,
                        ));
                    }
                }
                if name == Some("new") {
                    let params: Vec<Type> = components
                        .iter()
                        .map(|component| self.variable_type(component))
                        .collect();
                    if !methods.iter().any(|method| method.params == params) {
                        methods.push(implicit("new", params, Type::Primitive("void"), false));
                    }
                }
            }
            ENUM_DECL => {
                let this = self.declared_by(class);
                if name == Some("values") {
                    let all = this.array();
                    methods.push(implicit("values", Vec::new(), all, true));
                } else if name == Some("valueOf") {
                    methods.push(implicit("valueOf", vec![Type::string()], this, true));
                }
            }
            CLASS_DECL if name == Some("new") && methods.is_empty() => {
                methods.push(implicit("new", Vec::new(), Type::Primitive("void"), false));
            }
            _ => {}
        }
        methods
    }

    /// Whether a method declared in the file overrides one of a supertype,
    /// or implements it, as far as the supertypes are known.
    pub(crate) fn overrides(&self, method: &SyntaxNode) -> bool {
        !self.overridden(method).is_empty()
    }

    /// The methods of supertypes that a method declared in the file
    /// overrides or implements, as far as the supertypes are known.
    pub(crate) fn overridden(&self, method: &SyntaxNode) -> Vec<Method> {
        let Some(class) = ast::owner(method) else {
            return Vec::new();
        };
        if ast::has_modifier(method, STATIC_KW) || ast::has_modifier(method, PRIVATE_KW) {
            return Vec::new();
        }
        let name = ast::name_text(method);
        // Type parameters of the methods' own may have any name.
        let erased = |params: &[Type], vars: &[(Rc<str>, Type)]| -> Vec<Type> {
            let bound = |part: &Type| match part {
                Type::Var(name) | Type::Infer(name) => vars
                    .iter()
                    .find(|(var, _)| var == name)
                    .map(|(_, bound)| bound.clone()),
                _ => None,
            };
            params
                .iter()
                .map(|param| param.map(&bound).erased())
                .collect()
        };
        let params: Vec<Type> = ast::params(method)
            .iter()
            .map(|param| self.variable_type(param))
            .collect();
        let params = erased(&params, &self.declared_vars(method));
        let hierarchy = self.hierarchy(&self.declared_by(&class));
        let object = Type::object();
        // An interface has only the public methods of `Object`.
        let is_out_of_reach = |other: &Method| {
            ast::is_interface(&class) && &*other.owner == "java.lang.Object" && !other.is_public
        };
        // With another primitive type to return, or `void`, the two could not
        // be in one class: the one here is from before the JDK had the other.
        let returns = self.return_type(method);
        let may_return = |other: &Method| {
            returns == other.returns || !returns.is_primitive() && !other.returns.is_primitive()
        };
        let inherited = hierarchy.iter().skip(1).chain([&object]);
        inherited
            .flat_map(|ty| self.own_methods(ty, Some(&name)))
            .filter(|other| {
                !other.is_static
                    && !is_out_of_reach(other)
                    && !(other.node.as_ref())
                        .is_some_and(|node| ast::has_modifier(node, PRIVATE_KW))
                    && erased(&other.params, &other.vars) == params
                    && may_return(other)
            })
            .map(|method| Method {
                since: self.since(&method, &hierarchy),
                ..method
            })
            .collect()
    }

    /// The version of Java since when a class with this `hierarchy` has
    /// `method`: the elements of a `List` are a `SequencedCollection` in
    /// Java 21 only, whose methods it did not have before.
    fn since(&self, method: &Method, hierarchy: &[Type]) -> u8 {
        let since = |name: &str| jdk::class(name).map_or(0, jdk::Class::since);
        let owner = since(&method.owner);
        // The classes of the JDK that classes of the file extend.
        let is_named = || {
            hierarchy
                .iter()
                .filter(|ty| self.declaration(ty).is_some())
                .flat_map(|ty| self.supertypes(ty))
                .filter(|ty| ty.class_name().is_some_and(|name| since(name) >= owner))
                .any(|ty| self.is_a(&ty, &method.owner))
        };
        if owner == 0 || is_named() {
            method.since
        } else {
            method.since.max(owner)
        }
    }

    /// The abstract method of a functional interface.
    pub(crate) fn function(&self, ty: &Type) -> Option<Method> {
        if !matches!(self.kind(ty), Some("interface")) {
            return None;
        }
        let object = self.own_methods(&Type::object(), None);
        let mut found: Option<Method> = None;
        let mut concrete: Vec<Method> = Vec::new();
        for class in self.hierarchy(ty).iter() {
            for method in self.own_methods(class, None) {
                // A type parameter of the method's own may have any name.
                let erased = |method: &Method| -> Vec<Type> {
                    let open = |part: &Type| match part {
                        Type::Infer(_) => Some(Type::object()),
                        _ => None,
                    };
                    let params = method.params.iter();
                    params.map(|param| param.map(&open).erased()).collect()
                };
                let same =
                    |other: &Method| other.name == method.name && erased(other) == erased(&method);
                if !method.is_abstract {
                    concrete.push(method);
                    continue;
                }
                if object.iter().any(same) || concrete.iter().any(same) {
                    continue;
                }
                match &found {
                    None => found = Some(method),
                    Some(other) if same(other) => {}
                    Some(_) => return None,
                }
            }
        }
        found
    }

    // --- Calls -------------------------------------------------------------------

    /// The method that a call or `new` invokes, or a constructor's `this(…)`
    /// or `super(…)`. Its type parameters are filled in from the arguments;
    /// from the bodies of lambdas only `with_bodies`, since the types of
    /// their parameters depend on the call.
    pub(crate) fn resolve(&self, call: &SyntaxNode, with_bodies: bool) -> Option<Call> {
        let id = (key(call), with_bodies);
        self.open.ask(&self.calls, self.memos(), id, None, || {
            self.find_call(call, with_bodies, None)
        })
    }

    /// The method that a call invokes, with what argument `index` says about
    /// its type parameters left out.
    pub(super) fn resolve_without(&self, call: &SyntaxNode, index: usize) -> Option<Call> {
        let found = self.resolve(call, false)?;
        // One by one, the arguments of a long list would take too long.
        const MANY: usize = 50;
        if found.method.vars.is_empty() || child_node(call, ARG_LIST)?.children().count() > MANY {
            return Some(found);
        }
        self.find_call(call, false, Some(index))
    }

    /// Whether a call would still invoke the method it does if argument
    /// `index` had the type `ty`.
    pub(crate) fn is_same_with_argument(&self, call: &SyntaxNode, index: usize, ty: &Type) -> bool {
        let same = || {
            let args = ast::arguments(&child_node(call, ARG_LIST)?);
            let mut types: Vec<Type> = args.iter().map(|arg| self.argument(arg)).collect();
            ty.clone_into(types.get_mut(index)?);
            let other = self.select_by(&self.candidates(call)?, &args, &types)?;
            let found = self.resolve(call, false)?;
            Some(found.declared == other.method.params && found.one_by_one == other.one_by_one)
        };
        same().unwrap_or(false)
    }

    /// Whether a call takes `array`, its last argument, for its varargs, and
    /// would invoke the same method with the `elements` as arguments.
    pub(crate) fn takes_elements(
        &self,
        call: &SyntaxNode,
        array: &SyntaxNode,
        elements: &[SyntaxNode],
    ) -> bool {
        let is_same = || {
            let found = self.resolve(call, false)?;
            let mut args = ast::arguments(&child_node(call, ARG_LIST)?);
            args.pop();
            let is_last = args.len() + 1 == found.declared.len();
            if !found.method.is_varargs || found.one_by_one || !is_last {
                return None;
            }
            let ty = self.of(array);
            let Type::Array(element) = &ty else {
                return None;
            };
            match found.declared.last()? {
                Type::Array(param) if matches!(**param, Type::Infer(_)) => {
                    (!element.is_primitive()).then_some(())?;
                }
                param => (*param == ty).then_some(())?,
            }
            let mut types: Vec<Type> = args.iter().map(|arg| self.argument(arg)).collect();
            types.extend(elements.iter().map(|value| match value.kind() {
                ARRAY_INIT => (**element).clone(),
                _ => self.argument(value),
            }));
            args.extend(elements.iter().cloned());
            let other = self.select_by(&self.candidates(call)?, &args, &types)?;
            // One of an unknown type is hardly an array.
            let is_one_by_one =
                other.one_by_one || elements.len() == 1 && types.last() == Some(&Type::Unknown);
            Some(is_one_by_one && other.method.params == found.declared)
        };
        is_same().unwrap_or(false)
    }

    /// Whether a call would still invoke the method it does if what it is
    /// called on had the type `ty`.
    pub(crate) fn is_same_on(&self, call: &SyntaxNode, ty: &Type) -> bool {
        let same = || {
            let (name, args) = ast::call(call)?;
            let other = self.select(&self.methods(ty, name.text()), &ast::arguments(&args))?;
            let found = self.resolve(call, false)?;
            let erased = |params: &[Type]| -> Vec<Type> {
                params
                    .iter()
                    .map(|param| param.clone().upper().erased())
                    .collect()
            };
            Some(
                erased(&found.declared) == erased(&other.method.params)
                    && found.one_by_one == other.one_by_one
                    && found.is_certain
                    && other.is_certain,
            )
        };
        same().unwrap_or(false)
    }

    /// Whether a `from` can be assigned to a variable of type `to`, with no
    /// cast and without the compiler having to take anyone's word for it.
    /// `false` where that is not known.
    pub(crate) fn is_assignable(&self, from: &Type, to: &Type) -> bool {
        if self.converts(from, to, Phase::Loose) != Some(true) {
            return false;
        }
        if let (Type::Array(from), Type::Array(to)) = (from, to) {
            return from == to || self.is_assignable(from, to);
        }
        let Some(name) = to.class_name().filter(|_| !to.args().is_empty()) else {
            return true;
        };
        if *from == Type::Null {
            return true;
        }
        let Some(from) = self.as_super(&from.clone().boxed(), name) else {
            return false;
        };
        from.args().len() == to.args().len()
            && (from.args().iter().zip(to.args())).all(|(arg, wanted)| self.contains(wanted, arg))
    }

    /// Whether all that the type argument `arg` may be, `wanted` may be too.
    fn contains(&self, wanted: &Type, arg: &Type) -> bool {
        arg == wanted
            || match wanted {
                Type::Any => true,
                Type::Extends(bound) => self.is_assignable(&arg.clone().upper(), bound),
                Type::Super(bound) => match arg {
                    Type::Super(arg) => self.is_assignable(bound, arg),
                    Type::Any | Type::Extends(_) => false,
                    arg => self.is_assignable(bound, arg),
                },
                _ => false,
            }
    }

    /// `wide`, with type arguments that `other`, a subtype, has as well.
    pub(super) fn with_common_args(&self, wide: &Type, other: &Type) -> Type {
        let Type::Class(name, args) = wide else {
            return wide.clone();
        };
        let Some(other) = self.as_super(other, name).filter(|_| !args.is_empty()) else {
            return wide.clone();
        };
        if other.args().len() != args.len() {
            return Type::Class(name.clone(), Vec::new());
        }
        let args = args.iter().zip(other.args()).map(|(arg, other)| {
            if self.contains(arg, other) || !other.is_known() {
                arg.clone()
            } else if self.contains(other, arg) || !arg.is_known() {
                other.clone()
            } else {
                Type::Any
            }
        });
        Type::Class(name.clone(), args.collect())
    }

    fn find_call(
        &self,
        call: &SyntaxNode,
        with_bodies: bool,
        without: Option<usize>,
    ) -> Option<Call> {
        let args = ast::arguments(&child_node(call, ARG_LIST)?);
        let methods = self.candidates(call)?;
        let mut found = self.select(&methods, &args)?;
        found.declared.clone_from(&found.method.params);
        let inferred = self.infer(call, &found, &args, with_bodies, without);
        found.method = found.method.map(&|part| match part {
            Type::Infer(name) => inferred.get(name).cloned(),
            _ => None,
        });
        Some(found)
    }

    /// The methods that the name of a call may mean.
    fn candidates(&self, call: &SyntaxNode) -> Option<Vec<Method>> {
        if matches!(call.kind(), NEW_EXPR | ENUM_CONSTANT) {
            let ty = match call.kind() {
                ENUM_CONSTANT => self.declared_by(&ast::owner(call)?),
                _ => self.instance_type(call),
            };
            // Of `new List<>(…)`, the arguments have to say of what.
            let open = ty.args().contains(&Type::Unknown);
            return Some(self.constructors(&ty, open));
        }
        // `this(…)` and `super(…)` have no name of their own.
        if let Some(keyword) = significant_children(call).next().filter(|first| {
            matches!(first.kind(), THIS_EXPR | SUPER_EXPR)
                && significant_children(call).count() == 2
        }) {
            let class = self.declared_by(&ast::enclosing_type(call)?);
            return Some(match keyword.kind() {
                THIS_EXPR => self.methods(&class, "new"),
                _ => {
                    let superclass = self
                        .supertypes(&class)
                        .into_iter()
                        .find(|ty| self.kind(ty) == Some("class"))?;
                    self.methods(&superclass, "new")
                }
            });
        }
        let (name, _) = ast::call(call)?;
        let name = name.text();
        let Some(receiver) = ast::receiver(call) else {
            // The innermost class around that has a method of that name.
            for class in call.ancestors() {
                if !self.class_names.contains_key(&key(&class)) {
                    continue;
                }
                let is_inside = child_node(&class, CLASS_BODY)
                    .is_some_and(|body| body.text_range().contains_range(call.text_range()));
                if !is_inside {
                    continue;
                }
                let methods = self.methods(&self.declared_by(&class), name);
                if !methods.is_empty() {
                    return Some(methods);
                }
            }
            let mut methods = Vec::new();
            for class in self.imported(name) {
                methods.extend(self.methods(&class, name));
            }
            return Some(methods);
        };
        if let Some(class) = self.class_named(&receiver) {
            return Some(self.methods(&class, name));
        }
        // What nothing tells is not to be mistaken for a type parameter of
        // the method, which may have the same name.
        let settled = |part: &Type| matches!(part, Type::Infer(_)).then_some(Type::Unknown);
        let ty = self.of(&receiver).map(&settled);
        if name == "getClass" && !matches!(ty, Type::Unknown) {
            let class = Type::Extends(Box::new(self.erasure(&ty)));
            let mut methods = self.methods(&ty, name);
            for method in &mut methods {
                method.returns = Type::Class("java.lang.Class".into(), vec![class.clone()]);
            }
            return Some(methods);
        }
        Some(self.methods(&ty, name))
    }

    /// The constructors of a class, returning it; with its type parameters
    /// left `open`, or as `ty` has them.
    fn constructors(&self, ty: &Type, open: bool) -> Vec<Method> {
        let Type::Class(name, _) = ty else {
            return Vec::new();
        };
        let vars = self.vars(name);
        let ty = match self.open(ty) {
            Some(ty) if open => ty,
            _ => ty.clone(),
        };
        let mut methods = self.methods(&ty, "new");
        for method in &mut methods {
            method.returns = ty.clone();
            if open {
                method.vars.extend(vars.iter().cloned());
            }
        }
        methods
    }

    /// How many type parameters the class of a type has.
    pub(crate) fn param_count(&self, ty: &Type) -> usize {
        ty.class_name().map_or(0, |name| self.vars(name).len())
    }

    /// A class with its type parameters left open.
    pub(crate) fn open(&self, ty: &Type) -> Option<Type> {
        let name = ty.class_name()?;
        let vars = self.vars(name);
        let vars = vars.iter().map(|(name, _)| Type::Infer(name.clone()));
        Some(Type::Class(name.into(), vars.collect()))
    }

    /// What `new C<…>(…)` would make if it were written `new C<>(…)`: the
    /// type parameters that nothing says anything about stand for their
    /// bounds.
    pub(crate) fn diamond(&self, new: &SyntaxNode) -> Option<Type> {
        let ty = self.instance_type(new);
        let args = ast::arguments(&child_node(new, ARG_LIST)?);
        let vars = self.vars(ty.class_name()?);
        let constructors = self.constructors(&ty, true);
        let returned = match self.select(&constructors, &args) {
            Some(found) => {
                let inferred = self.infer(new, &found, &args, true, None);
                fill_inferred(&found.method.returns, &inferred)
            }
            // An interface has no constructor to say anything.
            None => self.open(&ty)?,
        };
        let target = self.target(new).unwrap_or(Type::Unknown);
        let made = self.matched(&returned, &returned, &target);
        Some(fill_inferred(&made, &vars.into_iter().collect()))
    }

    /// The method among `methods` that `args` select.
    fn select(&self, methods: &[Method], args: &[SyntaxNode]) -> Option<Call> {
        let types: Vec<Type> = args.iter().map(|arg| self.argument(arg)).collect();
        self.select_by(methods, args, &types)
    }

    fn select_by(&self, methods: &[Method], args: &[SyntaxNode], types: &[Type]) -> Option<Call> {
        for phase in [Phase::Strict, Phase::Loose, Phase::Varargs] {
            let one_by_one = phase == Phase::Varargs;
            let mut unsure = false;
            let applicable: Vec<&Method> = methods
                .iter()
                .filter(|method| {
                    let arity = if one_by_one {
                        method.is_varargs && args.len() + 1 >= method.params.len()
                    } else {
                        args.len() == method.params.len()
                    };
                    if !arity {
                        return false;
                    }
                    let mut answer = Some(true);
                    for (index, (arg, ty)) in args.iter().zip(types).enumerate() {
                        let accepts = method
                            .param(index, one_by_one)
                            .and_then(|param| self.accepts(&param, arg, ty, phase));
                        match accepts {
                            Some(false) => return false,
                            None => answer = None,
                            Some(true) => {}
                        }
                    }
                    unsure |= answer.is_none();
                    true
                })
                .collect();
            let Some(first) = applicable.first() else {
                continue;
            };
            let best = applicable
                .iter()
                .find(|method| {
                    applicable.iter().all(|other| {
                        std::ptr::eq(**method, *other)
                            || self.is_more_specific(method, other, args, one_by_one)
                    })
                })
                .unwrap_or(first);
            let others = if unsure {
                self.others(methods, best, types, args)
            } else {
                Vec::new()
            };
            return Some(Call {
                method: (*best).clone(),
                declared: Vec::new(),
                one_by_one,
                is_certain: others.is_empty(),
                has_certain_type: others.iter().all(|other| other.returns == best.returns),
            });
        }
        None
    }

    /// The methods other than `best` that may be the one that `args` select,
    /// once all their types are known.
    fn others<'a>(
        &self,
        methods: &'a [Method],
        best: &Method,
        types: &[Type],
        args: &[SyntaxNode],
    ) -> Vec<&'a Method> {
        let fits = |method: &Method, one_by_one: bool| {
            args.iter()
                .zip(types)
                .enumerate()
                .all(|(index, (arg, ty))| {
                    method.param(index, one_by_one).is_some_and(|param| {
                        self.accepts(&param, arg, ty, Phase::Loose) != Some(false)
                    })
                })
        };
        methods
            .iter()
            .filter(|method| {
                !std::ptr::eq(*method, best)
                    && (method.params.len() == args.len() && fits(method, false)
                        || method.is_varargs
                            && args.len() + 1 >= method.params.len()
                            && fits(method, true))
            })
            .collect()
    }

    /// The type of an argument; `Unknown` for one that takes its type from
    /// the parameter.
    fn argument(&self, arg: &SyntaxNode) -> Type {
        match ast::unparenthesized(arg).kind() {
            LAMBDA_EXPR | METHOD_REF => Type::Unknown,
            _ => self.of(arg),
        }
    }

    fn accepts(&self, param: &Type, arg: &SyntaxNode, ty: &Type, phase: Phase) -> Answer {
        let arg = ast::unparenthesized(arg);
        if !matches!(arg.kind(), LAMBDA_EXPR | METHOD_REF) {
            return self.converts(ty, param, phase);
        }
        match param {
            Type::Class(..) if self.is_declared(param) => {}
            Type::Infer(_) | Type::Unknown | Type::Class(..) => return None,
            _ => return Some(false),
        }
        let Some(method) = self.function(param) else {
            return Some(false);
        };
        if arg.kind() == METHOD_REF {
            return Some(true);
        }
        let returns_nothing = method.returns == Type::Primitive("void");
        let bare = arg.children().any(|child| child.kind() == PARAM);
        let arity = if bare { 1 } else { ast::params(&arg).len() };
        Some(
            method.params.len() == arity
                && match body_kind(&arg) {
                    Body::Value => !returns_nothing,
                    Body::Nothing => returns_nothing,
                    Body::Either => true,
                },
        )
    }

    fn is_more_specific(
        &self,
        method: &Method,
        other: &Method,
        args: &[SyntaxNode],
        one_by_one: bool,
    ) -> bool {
        (0..args.len()).all(|index| {
            let (Some(a), Some(b)) = (
                method.param(index, one_by_one),
                other.param(index, one_by_one),
            ) else {
                return false;
            };
            if self.is_subtype(&a, &b) == Some(true) {
                return true;
            }
            // Of two functional interfaces, the one whose value is used.
            let arg = ast::unparenthesized(&args[index]);
            matches!(arg.kind(), LAMBDA_EXPR | METHOD_REF)
                && match (self.function(&a), self.function(&b)) {
                    (Some(a), Some(b)) => {
                        let nothing = Type::Primitive("void");
                        let is_statement = arg.kind() == LAMBDA_EXPR
                            && arg
                                .children()
                                .last()
                                .is_some_and(|body| self.of(&body) == nothing);
                        if is_statement {
                            a.returns == nothing
                        } else {
                            b.returns == nothing
                                || a.returns.is_primitive() && !b.returns.is_primitive()
                        }
                    }
                    _ => false,
                }
        })
    }

    /// What the arguments of a call say about the type parameters of the
    /// method.
    fn infer(
        &self,
        call: &SyntaxNode,
        found: &Call,
        args: &[SyntaxNode],
        with_bodies: bool,
        without: Option<usize>,
    ) -> Inferred {
        let mut inferred = Inferred::new();
        let vars = &found.method.vars;
        if vars.is_empty() {
            return inferred;
        }
        if let Some(written) = child_node(call, TYPE_ARGS).filter(|_| call.kind() == METHOD_CALL) {
            let types = written.children().filter(|ty| ast::is_type(ty.kind()));
            for ((name, _), ty) in vars.iter().zip(types) {
                inferred.insert(name.clone(), self.written(&ty));
            }
            return inferred;
        }
        // Lambdas take the types of their parameters from the others.
        let is_function =
            |arg: &SyntaxNode| matches!(ast::unparenthesized(arg).kind(), LAMBDA_EXPR | METHOD_REF);
        for (index, arg) in args.iter().enumerate() {
            if Some(index) != without
                && !is_function(arg)
                && let Some(param) = found.method.param(index, found.one_by_one)
            {
                self.unify(&param, &self.of(arg), &mut inferred);
            }
        }
        if with_bodies {
            for (index, arg) in args.iter().enumerate() {
                if is_function(arg)
                    && let Some(param) = found.method.param(index, found.one_by_one)
                {
                    self.infer_from_body(&param, &ast::unparenthesized(arg), &mut inferred);
                }
            }
        }
        inferred
    }

    fn infer_from_body(&self, param: &Type, arg: &SyntaxNode, inferred: &mut Inferred) {
        let Some(function) = self.function(param) else {
            return;
        };
        let returned = if arg.kind() == METHOD_REF {
            let first = function.params.first().cloned();
            let first = first.map(|first| fill_inferred(&first, inferred).bound());
            self.reference_type(arg, function.params.len(), first)
        } else {
            let Some(body) = arg.children().last() else {
                return;
            };
            let values = if body.kind() == BLOCK {
                returned_by(&body)
            } else {
                vec![body]
            };
            let mut types = values.iter().map(|value| self.of(value).boxed());
            let Some(first) = types.next() else {
                return;
            };
            types.fold(first, |ty, other| self.common(&ty, &other))
        };
        self.unify(&function.returns, &returned, inferred);
    }

    /// What a method reference returns when it is given `arity` arguments,
    /// of which the first has the type `first`.
    fn reference_type(&self, reference: &SyntaxNode, arity: usize, first: Option<Type>) -> Type {
        let Some(target) = reference.children().next() else {
            return Type::Unknown;
        };
        let class = if ast::is_type(target.kind()) {
            Some(self.written(&target))
        } else {
            self.class_named(&target)
        };
        if child_token(reference, NEW_KW).is_some() {
            return class.unwrap_or(Type::Unknown);
        }
        let Some(name) = ast::tokens(reference)
            .filter(|token| token.kind() == IDENT)
            .last()
        else {
            return Type::Unknown;
        };
        let methods = match &class {
            Some(class) => {
                // `List::size` of a `List<String>` is that list's `size`.
                let named = class.class_name().unwrap_or_default();
                let receiver = first
                    .and_then(|first| self.as_super(&first, named))
                    .unwrap_or_else(|| class.clone());
                self.methods(&receiver, name.text())
                    .into_iter()
                    .filter(|method| method.params.len() + usize::from(!method.is_static) == arity)
                    .collect()
            }
            None => self.methods(&self.of(&target), name.text()),
        };
        let mut returns = methods.iter().map(|method| method.returns.clone());
        match returns.next() {
            Some(first) if returns.all(|other| other == first) => first.boxed(),
            _ => Type::Unknown,
        }
    }

    /// Finds what the open type parameters in `param` stand for if an
    /// argument of type `arg` is passed for it.
    fn unify(&self, param: &Type, arg: &Type, inferred: &mut Inferred) {
        match (param, arg) {
            (_, Type::Unknown | Type::Null) => {}
            (Type::Infer(name), _) => {
                let arg = arg.clone().boxed().bound();
                let known = inferred.get(name).cloned();
                let ty = match known {
                    None => arg,
                    Some(known) if !known.is_known() => arg,
                    Some(known) if known == arg || !arg.is_known() => known,
                    Some(known) => self.common(&known, &arg),
                };
                inferred.insert(name.clone(), ty);
            }
            (Type::Array(param), Type::Array(arg)) => self.unify(param, arg, inferred),
            (Type::Extends(param) | Type::Super(param), _) => {
                self.unify(param, &arg.clone().bound(), inferred);
            }
            (Type::Class(name, params), Type::Class(..) | Type::Var(_)) if !params.is_empty() => {
                let Some(arg) = self.as_super(arg, name) else {
                    return;
                };
                // What the argument leaves open itself, as `toList()` does,
                // may be known here.
                let mut open = Inferred::new();
                for (param, arg) in params.iter().zip(arg.args()) {
                    let known = fill_inferred(param, inferred).bound();
                    if known.is_known() {
                        self.unify(arg, &known, &mut open);
                    }
                }
                for (param, arg) in params.iter().zip(arg.args()) {
                    let arg = fill_inferred(arg, &open);
                    match param {
                        // The type parameter is some type, which only this
                        // much is known about.
                        Type::Infer(name) if arg != arg.clone().bound() => {
                            inferred.entry(name.clone()).or_insert(arg);
                        }
                        _ => self.unify(param, &arg, inferred),
                    }
                }
            }
            _ => {}
        }
    }

    /// `ty` with the type parameters filled in that have to stand for
    /// something if `returned` is to be `wanted`.
    pub(crate) fn matched(&self, ty: &Type, returned: &Type, wanted: &Type) -> Type {
        let mut inferred = Inferred::new();
        // Of what a wildcard allows, it is the bound that is chosen.
        let wanted = &match wanted {
            Type::Class(name, args) => {
                let args = args.iter().map(|arg| arg.clone().bound());
                Type::Class(name.clone(), args.collect())
            }
            other => other.clone(),
        };
        // What is wanted may be a supertype of what is returned.
        let returned = wanted
            .class_name()
            .and_then(|name| self.as_super(returned, name))
            .unwrap_or_else(|| returned.clone());
        self.unify(&returned, wanted, &mut inferred);
        fill_inferred(ty, &inferred)
    }

    pub(super) fn call_type(&self, call: &SyntaxNode) -> Type {
        if let Some(found) = self.resolve(call, true) {
            return if found.has_certain_type {
                found.method.returns.upper()
            } else {
                Type::Unknown
            };
        }
        // Whatever the class, that is `Object.toString()`.
        let is_to_string = ast::receiver(call).is_some()
            && ast::call(call).is_some_and(|(name, args)| {
                name.text() == "toString" && ast::arguments(&args).is_empty()
            });
        if is_to_string {
            Type::string()
        } else {
            Type::Unknown
        }
    }
}
