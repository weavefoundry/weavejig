//! The types of a file's expressions, as far as the file and the JDK tell.
//!
//! A file says how its own variables, fields and methods are declared, and
//! [`jdk`] knows the classes most of them are declared with. What comes from
//! elsewhere is [`Type::Unknown`], or a class of which only the name is
//! known. That goes for whatever is made of it, too, so a rule that needs a
//! type has to ask for one it knows.

mod calls;
mod exprs;
mod jdk;
mod memo;
#[cfg(test)]
mod tests;

pub(crate) use exprs::{binary_promoted, promoted};

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_node, child_token,
};

use crate::ast;
use memo::{Memo, Open, Provisional};

/// A type. Classes go by their full names: `java.util.Map.Entry`,
/// `com.example.Outer.Inner`, or as the file writes it if nothing says where
/// it is from.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Type {
    /// A primitive type, or `void`.
    Primitive(&'static str),
    /// The type of `null`.
    Null,
    /// A class or interface with its type arguments; none if it has no
    /// parameters or is used raw.
    Class(Rc<str>, Vec<Type>),
    Array(Box<Type>),
    /// A type parameter of the code around, as [`var_name`] calls it.
    Var(Rc<str>),
    /// A type parameter of a method that is being called, for as long as
    /// nothing tells what it stands for.
    Infer(Rc<str>),
    /// `?`, `? extends T` and `? super T`, as type arguments.
    Any,
    Extends(Box<Type>),
    Super(Box<Type>),
    Unknown,
}

const PRIMITIVES: [(&str, &str); 9] = [
    ("boolean", "java.lang.Boolean"),
    ("byte", "java.lang.Byte"),
    ("char", "java.lang.Character"),
    ("double", "java.lang.Double"),
    ("float", "java.lang.Float"),
    ("int", "java.lang.Integer"),
    ("long", "java.lang.Long"),
    ("short", "java.lang.Short"),
    ("void", "java.lang.Void"),
];

fn primitive(name: &str) -> Option<&'static str> {
    PRIMITIVES
        .iter()
        .find(|(primitive, _)| *primitive == name)
        .map(|(primitive, _)| *primitive)
}

impl Type {
    pub(crate) fn class(name: &str) -> Type {
        Type::Class(name.into(), Vec::new())
    }

    pub(crate) fn object() -> Type {
        Type::class("java.lang.Object")
    }

    fn string() -> Type {
        Type::class("java.lang.String")
    }

    pub(crate) fn array(self) -> Type {
        Type::Array(Box::new(self))
    }

    /// The full name of a class.
    pub(crate) fn class_name(&self) -> Option<&str> {
        match self {
            Type::Class(name, _) => Some(name),
            _ => None,
        }
    }

    pub(crate) fn is_class(&self, name: &str) -> bool {
        self.class_name() == Some(name)
    }

    pub(crate) fn is_string(&self) -> bool {
        self.is_class("java.lang.String")
    }

    pub(crate) fn is_primitive(&self) -> bool {
        matches!(self, Type::Primitive(_))
    }

    /// Whether this is a number or a `char`.
    pub(crate) fn is_numeric(&self) -> bool {
        matches!(self, Type::Primitive(name) if !matches!(*name, "boolean" | "void"))
    }

    pub(crate) fn args(&self) -> &[Type] {
        match self {
            Type::Class(_, args) => args,
            _ => &[],
        }
    }

    /// `java.lang.Integer` for `int`; any other type as it is.
    pub(crate) fn boxed(self) -> Type {
        match self {
            Type::Primitive(name) => PRIMITIVES
                .iter()
                .find(|(primitive, _)| *primitive == name)
                .map_or(Type::Unknown, |(_, class)| Type::class(class)),
            other => other,
        }
    }

    /// `int` for `java.lang.Integer`, and `int` itself.
    pub(crate) fn unboxed(&self) -> Option<&'static str> {
        match self {
            Type::Primitive(name) => Some(name),
            Type::Class(name, _) => PRIMITIVES
                .iter()
                .find(|(_, class)| **class == **name)
                .map(|(primitive, _)| *primitive),
            _ => None,
        }
    }

    /// The type without its type arguments.
    pub(crate) fn erased(&self) -> Type {
        match self {
            Type::Class(name, _) => Type::Class(name.clone(), Vec::new()),
            Type::Array(element) => element.erased().array(),
            other => other.clone(),
        }
    }

    /// What a value of a wildcard type can be used as: `T` for `? extends
    /// T`, `Object` for the others.
    pub(crate) fn upper(self) -> Type {
        match self {
            Type::Extends(bound) => *bound,
            Type::Any | Type::Super(_) => Type::object(),
            other => other,
        }
    }

    /// The type a wildcard is about: `T` for `? extends T` and `? super T`.
    fn bound(self) -> Type {
        match self {
            Type::Extends(bound) | Type::Super(bound) => *bound,
            Type::Any => Type::object(),
            other => other,
        }
    }

    /// The type with each part that `replace` has something else for
    /// replaced.
    fn map(&self, replace: &dyn Fn(&Type) -> Option<Type>) -> Type {
        if let Some(other) = replace(self) {
            return other;
        }
        let part = |ty: &Type| Box::new(ty.map(replace));
        match self {
            Type::Class(name, args) => Type::Class(
                name.clone(),
                args.iter().map(|arg| arg.map(replace)).collect(),
            ),
            Type::Array(element) => Type::Array(part(element)),
            // `? extends` a type that turned out to be a wildcard.
            Type::Extends(bound) => Type::Extends(Box::new(bound.map(replace).upper())),
            Type::Super(bound) => Type::Super(Box::new(bound.map(replace).bound())),
            other => other.clone(),
        }
    }

    /// Whether any part of the type is one `matches` accepts.
    pub(crate) fn has(&self, matches: &dyn Fn(&Type) -> bool) -> bool {
        matches(self)
            || match self {
                Type::Class(_, args) => args.iter().any(|arg| arg.has(matches)),
                Type::Array(part) | Type::Extends(part) | Type::Super(part) => part.has(matches),
                _ => false,
            }
    }

    /// Whether nothing about the type is left open.
    pub(crate) fn is_known(&self) -> bool {
        !self.has(&|part| matches!(part, Type::Unknown | Type::Infer(_)))
    }
}

/// As Java writes it, but with classes by their full names, save those of
/// `java.lang`.
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Primitive(name) => f.write_str(name),
            Type::Null => f.write_str("null"),
            Type::Class(name, args) => {
                f.write_str(name.strip_prefix("java.lang.").unwrap_or(name))?;
                for (index, arg) in args.iter().enumerate() {
                    write!(f, "{}{arg}", if index == 0 { "<" } else { ", " })?;
                }
                f.write_str(if args.is_empty() { "" } else { ">" })
            }
            Type::Array(element) => write!(f, "{element}[]"),
            Type::Var(name) => f.write_str(name.split('#').next().unwrap_or(name)),
            Type::Any | Type::Infer(_) => f.write_str("?"),
            Type::Extends(bound) => write!(f, "? extends {bound}"),
            Type::Super(bound) => write!(f, "? super {bound}"),
            Type::Unknown => f.write_str("(unknown)"),
        }
    }
}

/// A method or constructor, seen as a member of some type: the parameters of
/// that type are filled in.
#[derive(Debug, Clone)]
pub(crate) struct Method {
    pub(crate) name: Rc<str>,
    /// The full name of the class that declares it.
    pub(crate) owner: Rc<str>,
    /// The version of Java that gave it to its class; 0 for a method that is
    /// as old as the class, or older than Java 9.
    pub(crate) since: u8,
    pub(crate) is_public: bool,
    pub(crate) is_static: bool,
    /// The method or constructor in the file, if it is there.
    pub(crate) node: Option<SyntaxNode>,
    pub(crate) is_abstract: bool,
    pub(crate) is_varargs: bool,
    /// Its own type parameters, with their bounds.
    vars: Vec<(Rc<str>, Type)>,
    pub(crate) params: Vec<Type>,
    pub(crate) returns: Type,
}

impl Method {
    fn map(mut self, replace: &dyn Fn(&Type) -> Option<Type>) -> Method {
        for param in &mut self.params {
            *param = param.map(replace);
        }
        self.returns = self.returns.map(replace);
        self
    }

    /// The type of the parameter that takes argument `index`: for varargs
    /// given one by one, that of their elements.
    pub(crate) fn param(&self, index: usize, one_by_one: bool) -> Option<Type> {
        param_for(&self.params, index, one_by_one)
    }
}

fn param_for(params: &[Type], index: usize, one_by_one: bool) -> Option<Type> {
    if one_by_one && index + 1 >= params.len() {
        return match params.last()? {
            Type::Array(element) => Some((**element).clone()),
            _ => None,
        };
    }
    params.get(index).cloned()
}

/// The method that a call, or a `new`, is found to invoke.
#[derive(Debug, Clone)]
pub(crate) struct Call {
    /// The method, with its type parameters filled in as far as the
    /// arguments tell what they are.
    pub(crate) method: Method,
    /// The parameters of the method before that, with its type parameters
    /// open.
    declared: Vec<Type>,
    /// Whether its varargs are given one by one, and not as an array.
    pub(crate) one_by_one: bool,
    /// Whether the types known settle that it is this method and not
    /// another of its name.
    pub(crate) is_certain: bool,
    /// Whether they settle what type it returns: `Math.abs(unknown)` may be
    /// any number.
    pub(super) has_certain_type: bool,
}

impl Call {
    /// The type of the parameter that takes argument `index`, with the type
    /// parameters of the method open.
    pub(crate) fn declared_param(&self, index: usize) -> Option<Type> {
        param_for(&self.declared, index, self.one_by_one)
    }

    /// Whether argument `index` has a type that depends on a type parameter
    /// bounded by itself, such as `T extends Comparable<T>`.
    pub(crate) fn is_recursive(&self, index: usize) -> bool {
        let Some(param) = self.declared_param(index) else {
            return false;
        };
        self.method.vars.iter().any(|(name, bound)| {
            let is_var = |part: &Type| matches!(part, Type::Infer(var) if var == name);
            param.has(&is_var) && bound.has(&|part| matches!(part, Type::Var(var) if var == name))
        })
    }
}

/// `yes`, `no`, or `None` where it depends on what is not known.
type Answer = Option<bool>;

/// What a name declared in a scope is declared by.
type Names = Rc<HashMap<String, Vec<SyntaxNode>>>;

/// The declaration of a variable, and how it is reached.
#[derive(Debug, Clone)]
pub(crate) struct Variable {
    /// The declarator, parameter, pattern, resource or enum constant; `None`
    /// for a field of the JDK.
    pub(crate) node: Option<SyntaxNode>,
    pub(crate) ty: Type,
    pub(crate) is_field: bool,
}

type Key = (TextRange, SyntaxKind);

fn key(node: &SyntaxNode) -> Key {
    (node.text_range(), node.kind())
}

/// The types of one file.
pub(crate) struct Types {
    root: SyntaxNode,
    file: Rc<ast::Names>,
    /// The classes the file declares, by full name.
    classes: HashMap<Rc<str>, SyntaxNode>,
    class_names: HashMap<Key, Rc<str>>,
    /// The type parameters of the file's classes and methods.
    params: HashMap<Rc<str>, SyntaxNode>,
    hierarchies: RefCell<HashMap<Type, Rc<Vec<Type>>>>,
    exprs: Memo<Key, Type>,
    calls: Memo<(Key, bool), Option<Call>>,
    /// The expressions and calls whose types are being looked for.
    open: Open,
    scopes: RefCell<HashMap<Key, Names>>,
    /// The methods of each class; its constructors are called `new`.
    methods: RefCell<HashMap<Key, Names>>,
    /// The methods of a type by name, with those it inherits.
    inherited: RefCell<HashMap<(Type, String), Vec<Method>>>,
    /// The field of a type by name, which may be one it inherits.
    fields: RefCell<HashMap<(Type, String), Option<Variable>>>,
    names: RefCell<HashMap<(Key, String), Type>>,
    depth: Cell<usize>,
}

/// How deep the search for a type goes. Expressions nest deeper than this
/// only where a program wrote them.
const MAX_DEPTH: usize = 100;

impl Types {
    pub(crate) fn new(root: &SyntaxNode) -> Types {
        let file = ast::names(root);
        let mut classes: HashMap<Rc<str>, SyntaxNode> = HashMap::new();
        let mut class_names: HashMap<Key, Rc<str>> = HashMap::new();
        let mut params: HashMap<Rc<str>, SyntaxNode> = HashMap::new();
        for node in root.descendants() {
            if node.kind() == TYPE_PARAM {
                params.insert(var_name(&node), node);
                continue;
            }
            let is_anonymous = matches!(node.kind(), NEW_EXPR | ENUM_CONSTANT)
                && child_node(&node, CLASS_BODY).is_some();
            if !node.kind().is_type_decl() && !is_anonymous {
                continue;
            }
            let simple = ast::name_text(&node);
            let name: Rc<str> = match ast::owner(&node) {
                Some(owner) if !is_anonymous => {
                    let owner = class_names.get(&key(&owner));
                    format!("{}.{simple}", owner.map_or("", |name| name)).into()
                }
                None if !is_anonymous && node.parent().is_some_and(|parent| parent == *root) => {
                    qualified(&file.package, &simple).into()
                }
                // A local or anonymous class: no name can clash with this.
                _ => format!("{simple}#{}", u32::from(node.text_range().start())).into(),
            };
            class_names.insert(key(&node), name.clone());
            classes.entry(name).or_insert(node);
        }
        Types {
            root: root.clone(),
            file,
            classes,
            class_names,
            params,
            hierarchies: RefCell::default(),
            exprs: Memo::default(),
            calls: Memo::default(),
            open: Open::new(),
            scopes: RefCell::default(),
            methods: RefCell::default(),
            inherited: RefCell::default(),
            fields: RefCell::default(),
            names: RefCell::default(),
            depth: Cell::new(0),
        }
    }

    // --- Classes ---------------------------------------------------------------

    /// The declaration of a class, if it is in the file.
    pub(crate) fn declaration(&self, ty: &Type) -> Option<&SyntaxNode> {
        self.classes.get(ty.class_name()?)
    }

    /// Whether the members of a type can be looked up.
    pub(crate) fn is_declared(&self, ty: &Type) -> bool {
        match ty {
            Type::Class(name, _) => self.exists(name),
            _ => true,
        }
    }

    fn exists(&self, name: &str) -> bool {
        self.classes.contains_key(name) || jdk::class(name).is_some()
    }

    /// `class`, `interface`, `enum`, … for a class that is known.
    pub(crate) fn kind(&self, ty: &Type) -> Option<&'static str> {
        let name = ty.class_name()?;
        if let Some(node) = self.classes.get(name) {
            return Some(match node.kind() {
                INTERFACE_DECL => "interface",
                ENUM_DECL => "enum",
                RECORD_DECL => "record",
                ANNOTATION_TYPE_DECL => "annotation",
                _ => "class",
            });
        }
        jdk::class(name).map(|class| match class.kind() {
            "abstract" => "class",
            kind => kind,
        })
    }

    /// Whether a type is that of an interface or an abstract class: there
    /// is no saying what the objects of the type are.
    pub(crate) fn is_abstract(&self, ty: &Type) -> bool {
        match (self.declaration(ty), ty.class_name().and_then(jdk::class)) {
            (Some(node), _) => ast::is_interface(node) || ast::has_modifier(node, ABSTRACT_KW),
            (None, Some(class)) => !matches!(class.kind(), "class" | "enum"),
            (None, None) => false,
        }
    }

    pub(crate) fn is_enum(&self, ty: &Type) -> bool {
        self.kind(ty) == Some("enum")
    }

    /// The names of the constants of an enum that is known.
    pub(crate) fn enum_constants(&self, ty: &Type) -> Option<Vec<String>> {
        if !self.is_enum(ty) {
            return None;
        }
        if let Some(node) = self.declaration(ty) {
            let constants = ast::members(node)
                .into_iter()
                .filter(|member| member.kind() == ENUM_CONSTANT);
            return Some(
                constants
                    .map(|constant| ast::name_text(&constant))
                    .collect(),
            );
        }
        let class = jdk::class(ty.class_name()?)?;
        Some(class.constants().into_iter().map(str::to_string).collect())
    }

    /// Whether `names` are all the constants of an enum there are. `None`
    /// for anything but an enum that is known.
    pub(crate) fn covers(&self, ty: &Type, names: &[String]) -> Option<bool> {
        let constants = self.enum_constants(ty)?;
        Some(constants.iter().all(|constant| names.contains(constant)))
    }

    /// The type a declaration of the file declares, its parameters standing
    /// for themselves.
    pub(crate) fn declared_by(&self, class: &SyntaxNode) -> Type {
        let Some(name) = self.class_names.get(&key(class)) else {
            return Type::Unknown;
        };
        let vars = type_params(class)
            .iter()
            .map(|param| Type::Var(var_name(param)))
            .collect();
        Type::Class(name.clone(), vars)
    }

    /// The type parameters of a class, with their bounds.
    fn vars(&self, name: &str) -> Vec<(Rc<str>, Type)> {
        match self.classes.get(name) {
            Some(node) => self.declared_vars(node),
            None => jdk::class(name).map(jdk::Class::vars).unwrap_or_default(),
        }
    }

    /// The type parameters a class or method of the file declares.
    fn declared_vars(&self, node: &SyntaxNode) -> Vec<(Rc<str>, Type)> {
        type_params(node)
            .iter()
            .map(|param| (var_name(param), self.declared_bound(param)))
            .collect()
    }

    /// What replaces the type parameters of `ty`'s class in its members.
    fn arguments_of(&self, ty: &Type) -> HashMap<Rc<str>, Type> {
        let Type::Class(name, args) = ty else {
            return HashMap::new();
        };
        let vars = self.vars(name);
        if vars.len() == args.len() {
            let args = args.iter().cloned();
            return vars.into_iter().map(|(var, _)| var).zip(args).collect();
        }
        // A raw type: its members are what they are without generics.
        let object = Type::object();
        vars.into_iter()
            .map(|(var, bound)| match bound {
                Type::Class(..) => (var, bound.erased()),
                _ => (var, object.clone()),
            })
            .collect()
    }

    fn is_raw(&self, ty: &Type) -> bool {
        match ty {
            Type::Class(name, args) => args.is_empty() && !self.vars(name).is_empty(),
            _ => false,
        }
    }

    /// The direct supertypes of a type, as it instantiates them.
    pub(crate) fn supertypes(&self, ty: &Type) -> Vec<Type> {
        let Type::Class(name, _) = ty else {
            return Vec::new();
        };
        let mut found = if let Some(node) = self.classes.get(name) {
            self.declared_supertypes(node)
        } else if let Some(class) = jdk::class(name) {
            class.supertypes()
        } else {
            // Of a class that is not known, this much is.
            Vec::new()
        };
        if &**name != "java.lang.Object" {
            found.push(Type::object());
        }
        if self.is_raw(ty) {
            return found.iter().map(Type::erased).collect();
        }
        let args = self.arguments_of(ty);
        found.iter().map(|ty| fill(ty, &args)).collect()
    }

    fn declared_supertypes(&self, class: &SyntaxNode) -> Vec<Type> {
        let mut supertypes: Vec<Type> = match class.kind() {
            NEW_EXPR => ast::declared_type(class)
                .iter()
                .map(|ty| self.written(ty))
                .collect(),
            ENUM_CONSTANT => ast::owner(class)
                .iter()
                .map(|owner| self.declared_by(owner))
                .collect(),
            _ => class
                .children()
                .filter(|clause| matches!(clause.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
                .flat_map(|clause| clause.children().collect::<Vec<_>>())
                .filter(|ty| ast::is_type(ty.kind()))
                .map(|ty| self.written(&ty))
                .collect(),
        };
        let this = || vec![self.declared_by(class)];
        match class.kind() {
            ENUM_DECL => supertypes.push(Type::Class("java.lang.Enum".into(), this())),
            RECORD_DECL => supertypes.push(Type::class("java.lang.Record")),
            ANNOTATION_TYPE_DECL => {
                supertypes.push(Type::class("java.lang.annotation.Annotation"));
            }
            _ => {}
        }
        supertypes
    }

    /// The type and all its supertypes, nearest first.
    pub(crate) fn hierarchy(&self, ty: &Type) -> Rc<Vec<Type>> {
        if let Some(known) = self.hierarchies.borrow().get(ty) {
            return known.clone();
        }
        let mut seen = HashSet::new();
        let mut all = vec![self.bound_of(ty)];
        let mut at = 0;
        while let Some(ty) = all.get(at) {
            at += 1;
            for ty in self.supertypes(ty) {
                if ty
                    .class_name()
                    .is_some_and(|name| seen.insert(Rc::<str>::from(name)))
                {
                    all.push(ty);
                }
            }
        }
        let all = Rc::new(all);
        self.hierarchies
            .borrow_mut()
            .insert(ty.clone(), all.clone());
        all
    }

    /// Whether a class is known, and all that it extends and implements.
    pub(crate) fn is_known_throughout(&self, ty: &Type) -> bool {
        ty.is_known() && self.hierarchy(ty).iter().all(|ty| self.is_declared(ty))
    }

    /// Whether a type is the class `name`. A class that is written by its
    /// simple name and nowhere to be found is taken to be from the package
    /// that the file is in or imports with `*`.
    pub(crate) fn is_class(&self, ty: &Type, name: &str) -> bool {
        ty.is_class(name)
            || name.rsplit_once('.').is_some_and(|(package, simple)| {
                ty.is_class(simple)
                    && !self.exists(simple)
                    && (self.file.package == package
                        || self
                            .file
                            .imports
                            .iter()
                            .any(|import| import.is_wildcard && import.name == package))
            })
    }

    /// The type as an instance of the class `name`, which it is or extends:
    /// `Collection<String>` for `ArrayList<String>`.
    pub(crate) fn as_super(&self, ty: &Type, name: &str) -> Option<Type> {
        if ty.is_class(name) {
            return Some(ty.clone());
        }
        self.hierarchy(ty)
            .iter()
            .find(|ty| self.is_class(ty, name))
            .cloned()
    }

    /// Whether a type is certainly the class `name` or a subclass.
    pub(crate) fn is_a(&self, ty: &Type, name: &str) -> bool {
        self.as_super(ty, name).is_some()
    }

    /// The bound that the file declares for a type parameter of its own.
    fn var_bound(&self, ty: &Type) -> Option<Type> {
        let Type::Var(name) = ty else { return None };
        Some(self.declared_bound(self.params.get(name)?))
    }

    /// The bound of a type parameter; `Object` if it has none to be found.
    pub(crate) fn bound_of(&self, ty: &Type) -> Type {
        if !matches!(ty, Type::Var(_)) {
            return ty.clone();
        }
        match self.var_bound(ty) {
            // Of a method of the JDK, none is known here.
            None => Type::object(),
            Some(Type::Var(_)) => Type::Unknown,
            Some(bound) => bound,
        }
    }

    /// A type without type arguments and type parameters.
    fn erasure(&self, ty: &Type) -> Type {
        match ty {
            Type::Array(element) => self.erasure(element).array(),
            ty => self.bound_of(ty).erased(),
        }
    }

    fn declared_bound(&self, param: &SyntaxNode) -> Type {
        child_node(param, TYPE_BOUND)
            .and_then(|bound| ast::declared_type(&bound))
            .map_or_else(Type::object, |bound| self.written(&bound))
    }

    // --- Types as written --------------------------------------------------------

    /// The type that a type of the file's text stands for.
    pub(crate) fn written(&self, ty: &SyntaxNode) -> Type {
        match ty.kind() {
            PRIMITIVE_TYPE => ast::tokens(ty)
                .last()
                .and_then(|token| primitive(token.text()))
                .map_or(Type::Unknown, Type::Primitive),
            ARRAY_TYPE => match ast::declared_type(ty) {
                Some(element) => self.written(&element).array(),
                None => Type::Unknown,
            },
            WILDCARD_TYPE => match ast::declared_type(ty) {
                None => Type::Any,
                Some(bound) if child_token(ty, SUPER_KW).is_some() => {
                    Type::Super(Box::new(self.written(&bound)))
                }
                Some(bound) => Type::Extends(Box::new(self.written(&bound))),
            },
            NAMED_TYPE => {
                let idents: Vec<SyntaxToken> = ast::tokens(ty)
                    .filter(|token| token.kind() == IDENT)
                    .collect();
                let name = idents.iter().map(SyntaxToken::text).collect::<Vec<_>>();
                // The arguments of the innermost class, after its name.
                let args = ty
                    .children()
                    .filter(|child| child.kind() == TYPE_ARGS)
                    .last()
                    .filter(|args| {
                        idents.last().is_some_and(|name| {
                            args.text_range().start() >= name.text_range().end()
                        })
                    });
                let named = self.named(ty, &name.join("."));
                match (named, args) {
                    (Type::Class(name, _), Some(args)) => {
                        let written: Vec<Type> = args
                            .children()
                            .filter(|arg| ast::is_type(arg.kind()))
                            .map(|arg| self.written(&arg))
                            .collect();
                        // `<>` leaves them to be found out.
                        let args = if written.is_empty() {
                            vec![Type::Unknown; self.vars(&name).len().max(1)]
                        } else {
                            written
                        };
                        Type::Class(name, args)
                    }
                    (named, _) => named,
                }
            }
            // `A & B` is both, `A | B` either.
            INTERSECTION_TYPE => {
                ast::declared_type(ty).map_or(Type::Unknown, |first| self.written(&first))
            }
            _ => Type::Unknown,
        }
    }

    /// The class or type parameter that a name stands for at `site`.
    pub(crate) fn named(&self, site: &SyntaxNode, name: &str) -> Type {
        let (first, rest) = name.split_once('.').unwrap_or((name, ""));
        let around = site
            .ancestors()
            .skip(1)
            .find(|node| {
                node.kind().is_type_decl()
                    || matches!(
                        node.kind(),
                        METHOD_DECL | CONSTRUCTOR_DECL | NEW_EXPR | BLOCK
                    )
            })
            .map_or((self.root.text_range(), COMPILATION_UNIT), |node| {
                key(&node)
            });
        let cached = (around, first.to_string());
        let known = self.names.borrow().get(&cached).cloned();
        let ty = known.unwrap_or_else(|| {
            let found = self.find_named(site, first);
            self.names.borrow_mut().insert(cached, found.clone());
            found
        });
        if rest.is_empty() {
            return ty;
        }
        if let Type::Class(outer, _) = &ty
            && self.exists(outer)
        {
            let mut outer = outer.clone();
            for part in rest.split('.') {
                outer = self
                    .member_class(&outer, part)
                    .unwrap_or_else(|| format!("{outer}.{part}").into());
            }
            return Type::Class(outer, Vec::new());
        }
        // A name that starts with a package, or with an imported class.
        match &ty {
            Type::Class(outer, _) if !self.exists(name) && outer.contains('.') => {
                Type::class(&format!("{outer}.{rest}"))
            }
            _ => Type::class(name),
        }
    }

    fn find_named(&self, site: &SyntaxNode, name: &str) -> Type {
        for scope in site.ancestors() {
            if let Some(param) = type_params(&scope)
                .iter()
                .find(|param| ast::name_text(param) == name)
            {
                return Type::Var(var_name(param));
            }
            let is_class = self.class_names.contains_key(&key(&scope));
            if scope.kind().is_type_decl() && ast::name_text(&scope) == name {
                return self.class_of(&scope);
            }
            if is_class
                && let Some(class) = self.class_names.get(&key(&scope))
                // What is written in `extends` is not inside the class.
                && child_node(&scope, CLASS_BODY)
                    .is_some_and(|body| body.text_range().contains_range(site.text_range()))
                && let Some(member) = self.member_class(class, name)
            {
                return Type::Class(member, Vec::new());
            }
            if matches!(scope.kind(), BLOCK | SWITCH_GROUP | COMPILATION_UNIT)
                && let Some(local) = scope
                    .children()
                    .find(|node| node.kind().is_type_decl() && ast::name_text(node) == name)
            {
                return self.class_of(&local);
            }
        }
        if let Some(import) = self
            .file
            .imports
            .iter()
            .find(|import| import.simple_name() == Some(name))
        {
            return Type::class(&import.name);
        }
        let on_demand = self
            .file
            .imports
            .iter()
            .filter(|import| import.is_wildcard)
            .map(|import| format!("{}.{name}", import.name));
        on_demand
            .chain([
                qualified(&self.file.package, name),
                format!("java.lang.{name}"),
            ])
            .find(|name| self.exists(name))
            .map_or_else(|| Type::class(name), |name| Type::class(&name))
    }

    pub(crate) fn class_of(&self, node: &SyntaxNode) -> Type {
        self.class_names
            .get(&key(node))
            .map_or(Type::Unknown, |name| Type::Class(name.clone(), Vec::new()))
    }

    /// The class `simple` that is a member of the class `outer`, declared in
    /// it or inherited.
    fn member_class(&self, outer: &str, simple: &str) -> Option<Rc<str>> {
        let mut seen = HashSet::new();
        let mut next = vec![Rc::<str>::from(outer)];
        while let Some(outer) = next.pop() {
            if !seen.insert(outer.clone()) {
                continue;
            }
            let member = format!("{outer}.{simple}");
            if self.exists(&member) {
                return Some(member.into());
            }
            if let Some(node) = self.classes.get(&outer) {
                // By name only: the arguments of the supertypes may be
                // what is being looked up.
                let named = node
                    .children()
                    .filter(|clause| matches!(clause.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE))
                    .flat_map(|clause| clause.children().collect::<Vec<_>>())
                    .chain(
                        (node.kind() == NEW_EXPR)
                            .then(|| ast::declared_type(node))
                            .flatten(),
                    )
                    .filter(|ty| ty.kind() == NAMED_TYPE)
                    .filter_map(|ty| {
                        let named = self.named(&ty, &crate::classes::type_name(&ty));
                        named.class_name().map(Rc::from)
                    });
                next.extend(named);
            } else if let Some(class) = jdk::class(&outer) {
                let named = class.supertypes().into_iter().filter_map(|ty| match ty {
                    Type::Class(name, _) => Some(name),
                    _ => None,
                });
                next.extend(named);
            }
        }
        None
    }

    // --- Variables ---------------------------------------------------------------

    /// What the simple name `name` refers to at `site`, if it is a variable.
    pub(crate) fn variable(&self, site: &SyntaxNode, name: &str) -> Option<Variable> {
        let at = site.text_range().start();
        for scope in site.ancestors().skip(1) {
            let is_class = self.class_names.contains_key(&key(&scope));
            if is_class
                && child_node(&scope, CLASS_BODY)
                    .is_some_and(|body| body.text_range().contains_range(site.text_range()))
            {
                if let Some(found) = self.field(&self.declared_by(&scope), name) {
                    return Some(found);
                }
                continue;
            }
            if !declares_names(scope.kind()) {
                continue;
            }
            let names = self.names_of(&scope);
            let Some(nodes) = names.get(name) else {
                continue;
            };
            // The last one before: patterns can give a name twice.
            let node = nodes
                .iter()
                .rfind(|node| node.kind() == PARAM || node.text_range().start() < at);
            if let Some(node) = node {
                return Some(Variable {
                    node: Some(node.clone()),
                    ty: self.variable_type(node),
                    is_field: false,
                });
            }
        }
        self.imported(name)
            .find_map(|class| self.field(&class, name))
    }

    /// The classes that `import static` takes the member `name` from.
    fn imported<'a>(&'a self, name: &'a str) -> impl Iterator<Item = Type> + 'a {
        self.file
            .imports
            .iter()
            .filter(move |import| {
                import.is_static
                    && (import.is_wildcard || import.name.rsplit('.').next() == Some(name))
            })
            .map(|import| match import.is_wildcard {
                true => Type::class(&import.name),
                false => Type::class(import.qualifier()),
            })
    }

    /// The names a scope declares, with their declarations in order.
    fn names_of(&self, scope: &SyntaxNode) -> Names {
        if let Some(names) = self.scopes.borrow().get(&key(scope)) {
            return names.clone();
        }
        let mut names: HashMap<String, Vec<SyntaxNode>> = HashMap::new();
        let mut add = |node: SyntaxNode| {
            if let Some(name) = ast::name(&node) {
                names.entry(name.text().to_string()).or_default().push(node);
            }
        };
        match scope.kind() {
            METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | FIELD_DECL => {
                ast::params(scope).into_iter().for_each(&mut add);
                // Where a pattern variable is in scope depends on how the
                // code flows; anywhere after the pattern is close enough.
                scope
                    .descendants()
                    .filter(|node| node.kind() == TYPE_PATTERN)
                    .for_each(&mut add);
            }
            LAMBDA_EXPR => {
                let bare = scope.children().filter(|child| child.kind() == PARAM);
                ast::params(scope)
                    .into_iter()
                    .chain(bare)
                    .for_each(&mut add);
            }
            CATCH_CLAUSE => scope
                .children()
                .filter(|child| child.kind() == PARAM)
                .for_each(&mut add),
            TRY_STMT => child_node(scope, RESOURCE_LIST)
                .iter()
                .flat_map(SyntaxNode::children)
                .filter(|resource| ast::declared_type(resource).is_some())
                .for_each(&mut add),
            _ => scope
                .children()
                .filter(|child| child.kind() == LOCAL_VAR_DECL)
                .flat_map(|decl| decl.children().collect::<Vec<_>>())
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .for_each(&mut add),
        }
        let names = Rc::new(names);
        self.scopes.borrow_mut().insert(key(scope), names.clone());
        names
    }

    /// The field `name` of a type: its own or an inherited one.
    pub(crate) fn field(&self, ty: &Type, name: &str) -> Option<Variable> {
        if matches!(ty, Type::Array(_)) {
            return (name == "length").then(|| Variable {
                node: None,
                ty: Type::Primitive("int"),
                is_field: true,
            });
        }
        let question = (ty.clone(), name.to_string());
        if let Some(known) = self.fields.borrow().get(&question) {
            return known.clone();
        }
        let found = self.find_field(ty, name);
        self.fields.borrow_mut().insert(question, found.clone());
        found
    }

    fn find_field(&self, ty: &Type, name: &str) -> Option<Variable> {
        self.hierarchy(ty).iter().find_map(|ty| {
            let class = ty.class_name()?;
            let (node, declared) = match self.classes.get(class) {
                Some(node) => {
                    let field = self.declared_field(node, name)?;
                    (Some(field.clone()), self.variable_type(&field))
                }
                None => (None, jdk::class(class)?.field(name)?.0),
            };
            Some(Variable {
                node,
                ty: fill(&declared, &self.arguments_of(ty)).upper(),
                is_field: true,
            })
        })
    }

    /// The declarator, record component or enum constant `name` of a class.
    fn declared_field(&self, class: &SyntaxNode, name: &str) -> Option<SyntaxNode> {
        // One table for each class body: fields are asked for often.
        let body = child_node(class, CLASS_BODY)?;
        let known = self.scopes.borrow().get(&key(&body)).cloned();
        let names = known.unwrap_or_else(|| {
            let mut names: HashMap<String, Vec<SyntaxNode>> = HashMap::new();
            let components = (class.kind() == RECORD_DECL).then(|| ast::params(class));
            let members = body.children().flat_map(|member| match member.kind() {
                FIELD_DECL => member
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                    .collect(),
                ENUM_CONSTANT => vec![member],
                _ => Vec::new(),
            });
            for node in components.into_iter().flatten().chain(members) {
                names.entry(ast::name_text(&node)).or_default().push(node);
            }
            let names = Rc::new(names);
            self.scopes.borrow_mut().insert(key(&body), names.clone());
            names
        });
        names.get(name)?.first().cloned()
    }

    /// The type of a variable, from its declaration or, for `var` and the
    /// parameters of lambdas, from what it is given.
    pub(crate) fn variable_type(&self, node: &SyntaxNode) -> Type {
        if node.kind() == ENUM_CONSTANT {
            return ast::owner(node).map_or(Type::Unknown, |owner| self.declared_by(&owner));
        }
        let declared = match node.kind() {
            VARIABLE_DECLARATOR => node.parent().and_then(|decl| ast::declared_type(&decl)),
            _ => ast::declared_type(node),
        };
        let is_var = declared.as_ref().is_some_and(is_var_type);
        if let Some(ty) = declared.filter(|_| !is_var) {
            let mut written = self.written(&ty);
            let dims = ast::tokens(node)
                .filter(|token| matches!(token.kind(), L_BRACK | ELLIPSIS))
                .count();
            for _ in 0..dims {
                written = written.array();
            }
            return written;
        }
        let parent = node.parent();
        match node.kind() {
            VARIABLE_DECLARATOR => {
                let foreach = parent
                    .and_then(|decl| decl.parent())
                    .filter(|statement| statement.kind() == FOREACH_STMT);
                if let Some(iterated) = foreach.and_then(|statement| {
                    statement
                        .children()
                        .find(|child| child.kind() != LOCAL_VAR_DECL)
                }) {
                    return self.element(&self.of(&iterated));
                }
                node.children()
                    .next()
                    .map_or(Type::Unknown, |value| self.of(&value))
            }
            RESOURCE => node
                .children()
                .find(|child| !ast::is_type(child.kind()) && child.kind() != MODIFIERS)
                .map_or(Type::Unknown, |value| self.of(&value)),
            PARAM => {
                let lambda = node
                    .ancestors()
                    .skip(1)
                    .take(2)
                    .find(|node| node.kind() == LAMBDA_EXPR);
                lambda.map_or(Type::Unknown, |lambda| self.lambda_param(&lambda, node))
            }
            _ => Type::Unknown,
        }
    }

    /// What `for (var x : …)` goes through.
    pub(crate) fn element(&self, iterated: &Type) -> Type {
        match iterated {
            Type::Array(element) => (**element).clone(),
            _ => match self.as_super(iterated, "java.lang.Iterable") {
                Some(iterable) => match iterable.args() {
                    [element] => element.clone().upper(),
                    _ => Type::object(),
                },
                None => Type::Unknown,
            },
        }
    }

    /// The type of the parameter `param` of a lambda that does not say.
    fn lambda_param(&self, lambda: &SyntaxNode, param: &SyntaxNode) -> Type {
        let bare = lambda.children().filter(|child| child.kind() == PARAM);
        let index = ast::params(lambda)
            .into_iter()
            .chain(bare)
            .position(|other| other == *param);
        let target = self.lambda_target(lambda);
        index
            .and_then(|index| {
                let method = self.function(&target)?;
                method.params.get(index).cloned()
            })
            .map_or(Type::Unknown, |ty| match ty {
                Type::Infer(_) => Type::Unknown,
                ty => ty.bound(),
            })
    }

    /// The functional interface a lambda or method reference is used as.
    pub(crate) fn lambda_target(&self, lambda: &SyntaxNode) -> Type {
        self.target(lambda).unwrap_or(Type::Unknown)
    }

    /// The type that the place an expression is in wants it to have: that of
    /// the variable it is assigned to or the parameter it is passed for,
    /// whatever the expression itself says about it. `None` for a place that
    /// takes any type, such as an operand or the receiver of a call.
    pub(crate) fn target(&self, expr: &SyntaxNode) -> Option<Type> {
        let value = whole_value(expr);
        let parent = value.parent()?;
        match parent.kind() {
            ARG_LIST => Some(self.parameter(&value).unwrap_or(Type::Unknown)),
            VARIABLE_DECLARATOR => {
                let is_var = parent.parent().is_some_and(|decl| is_var(&decl));
                (!is_var).then(|| self.assigned(&value))
            }
            RESOURCE => (!is_var(&parent)).then(|| self.assigned(&value)),
            ASSIGN_EXPR => {
                let is_value = parent.children().next().is_some_and(|to| to != value);
                (is_value && ast::operator(&parent) == "=").then(|| self.assigned(&value))
            }
            LAMBDA_EXPR | RETURN_STMT | ARRAY_INIT | CAST_EXPR => Some(self.assigned(&value)),
            _ => None,
        }
    }

    /// The type of the parameter that an argument is passed for.
    fn parameter(&self, arg: &SyntaxNode) -> Option<Type> {
        let args = arg.parent()?;
        let call = args.parent()?;
        let index = args.children().position(|other| other == *arg)?;
        let found = self.resolve_without(&call, index)?;
        let param = found.method.param(index, found.one_by_one)?;
        if param.is_known() {
            return Some(param);
        }
        // What the call is used as may tell what its arguments do not:
        // `Comparator<T> c = comparing(t -> …)`.
        match self.target(&call) {
            Some(used_as) => Some(self.matched(&param, &found.method.returns, &used_as)),
            None => Some(param),
        }
    }

    /// The type that an expression is converted to by an assignment, an
    /// initializer, a `return` or a cast around it.
    fn assigned(&self, expr: &SyntaxNode) -> Type {
        let Some(parent) = expr.parent() else {
            return Type::Unknown;
        };
        match parent.kind() {
            VARIABLE_DECLARATOR => self.variable_type(&parent),
            RESOURCE if ast::declared_type(&parent).is_some() => self.variable_type(&parent),
            ASSIGN_EXPR => match parent.children().next() {
                Some(target) if target != *expr => self.of(&target),
                _ => Type::Unknown,
            },
            CAST_EXPR => ast::declared_type(&parent).map_or(Type::Unknown, |ty| self.written(&ty)),
            RETURN_STMT => self.returned(&parent),
            LAMBDA_EXPR => self
                .function(&self.lambda_target(&parent))
                .map_or(Type::Unknown, |method| method.returns.bound()),
            ARRAY_INIT => match self.array_type(&parent) {
                Type::Array(element) => *element,
                _ => Type::Unknown,
            },
            _ => Type::Unknown,
        }
    }

    /// The type of what a `return` returns.
    fn returned(&self, statement: &SyntaxNode) -> Type {
        let around = statement.ancestors().find(|node| {
            matches!(node.kind(), METHOD_DECL | LAMBDA_EXPR | CONSTRUCTOR_DECL)
                || self.class_names.contains_key(&key(node))
        });
        match around {
            Some(method) if method.kind() == METHOD_DECL => self.return_type(&method),
            Some(lambda) if lambda.kind() == LAMBDA_EXPR => self
                .function(&self.lambda_target(&lambda))
                .map_or(Type::Unknown, |method| method.returns.bound()),
            _ => Type::Unknown,
        }
    }

    fn return_type(&self, method: &SyntaxNode) -> Type {
        let mut ty = ast::declared_type(method).map_or(Type::Unknown, |ty| self.written(&ty));
        // `int f()[]`, from before Java.
        for _ in ast::tokens(method).filter(|token| token.kind() == L_BRACK) {
            ty = ty.array();
        }
        ty
    }

    /// The type of the array that `{ … }` makes.
    fn array_type(&self, init: &SyntaxNode) -> Type {
        let Some(parent) = init.parent() else {
            return Type::Unknown;
        };
        match parent.kind() {
            ARRAY_CREATION_EXPR => self.of(&parent),
            _ => self.assigned(init),
        }
    }
}

/// The expression that `expr` is all of the value of, or one of the values
/// of: a conditional it is a branch of, a `switch` it is a result of.
pub(crate) fn whole_value(expr: &SyntaxNode) -> SyntaxNode {
    let mut value = expr.clone();
    while let Some(parent) = value.parent() {
        let outer = match parent.kind() {
            PAREN_EXPR => Some(parent),
            CONDITIONAL_EXPR if parent.children().next().is_some_and(|first| first != value) => {
                Some(parent)
            }
            YIELD_STMT => parent.ancestors().find(|node| node.kind() == SWITCH_EXPR),
            EXPR_STMT => parent
                .parent()
                .filter(|rule| rule.kind() == SWITCH_RULE)
                .and_then(|rule| rule.parent()?.parent())
                .filter(|switch| switch.kind() == SWITCH_EXPR),
            _ => None,
        };
        match outer {
            Some(outer) => value = outer,
            None => break,
        }
    }
    value
}

fn is_var_type(ty: &SyntaxNode) -> bool {
    ty.kind() == NAMED_TYPE && ty.children().next().is_none() && ast::compact(ty) == "var"
}

/// Whether a variable is declared with `var`.
pub(crate) fn is_var(declaration: &SyntaxNode) -> bool {
    ast::declared_type(declaration).is_none_or(|ty| is_var_type(&ty))
}

fn qualified(package: &str, name: &str) -> String {
    if package.is_empty() {
        name.to_string()
    } else {
        format!("{package}.{name}")
    }
}

fn type_params(node: &SyntaxNode) -> Vec<SyntaxNode> {
    // Other nodes may have very many children to look through.
    if !node.kind().is_type_decl() && !matches!(node.kind(), METHOD_DECL | CONSTRUCTOR_DECL) {
        return Vec::new();
    }
    child_node(node, TYPE_PARAMS)
        .map(|params| {
            params
                .children()
                .filter(|child| child.kind() == TYPE_PARAM)
                .collect()
        })
        .unwrap_or_default()
}

/// What a type parameter is called here: two methods can each have a `T`.
fn var_name(param: &SyntaxNode) -> Rc<str> {
    let at = u32::from(param.text_range().start());
    format!("{}#{at}", ast::name_text(param)).into()
}

fn declares_names(scope: SyntaxKind) -> bool {
    matches!(
        scope,
        BLOCK
            | SWITCH_GROUP
            | SWITCH_RULE
            | FOR_STMT
            | FOREACH_STMT
            | TRY_STMT
            | CATCH_CLAUSE
            | LAMBDA_EXPR
            | METHOD_DECL
            | CONSTRUCTOR_DECL
            | INITIALIZER_BLOCK
            | FIELD_DECL
    )
}

/// `ty` with its type parameters replaced by what they stand for.
fn fill(ty: &Type, args: &HashMap<Rc<str>, Type>) -> Type {
    if args.is_empty() {
        return ty.clone();
    }
    ty.map(&|part| match part {
        Type::Var(name) => args.get(name).cloned(),
        _ => None,
    })
}
