//! The public API of the JDK, which is what a file's types mostly come from.
//!
//! `jdk.txt` lists it, one class after the other. A class starts with a line
//! for its kind, name, type parameters and supertypes; its members follow,
//! indented by a space:
//!
//! ```text
//! interface java.util.Set<E> java.util.Collection<E>
//!  abstract contains(Object)boolean
//!  10 static <E>copyOf(java.util.Collection<+E>)java.util.Set<E>
//! class java.io.CharArrayWriter java.io.Writer
//!  new(int)
//!  protected count int
//! ```
//!
//! Classes of `java.lang` go without their package, `+T` is `? extends T`
//! and `-T` is `? super T`, and `<T:Number>` bounds a type parameter. A
//! number before a class is the version of Java that it is new in, if that is
//! after Java 8; one before a method, the version that gave it to its class,
//! if the class is older.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use super::{Method, Type};

/// A class of the JDK: its lines of `jdk.txt`.
#[derive(Clone, Copy)]
pub(super) struct Class {
    since: u8,
    header: &'static str,
    members: &'static str,
}

static CLASSES: LazyLock<HashMap<&'static str, Class>> = LazyLock::new(|| {
    let mut classes = HashMap::new();
    let mut rest = include_str!("jdk.txt");
    // The first line is a comment.
    while let Some((header, after)) = rest.split_once('\n') {
        let end = after
            .match_indices('\n')
            .map(|(at, _)| at + 1)
            .find(|at| !after[*at..].starts_with(' '));
        let end = if after.starts_with(' ') {
            end.unwrap_or(after.len())
        } else {
            0
        };
        let members = &after[..end];
        let (since, header) = match header.split_once(' ') {
            Some((since, header)) if since.starts_with(|c: char| c.is_ascii_digit()) => {
                (since.parse().unwrap_or(0), header)
            }
            _ => (0, header),
        };
        let class = Class {
            since,
            header,
            members,
        };
        classes.insert(class.name(), class);
        rest = &after[end..];
    }
    classes
});

/// The class with the full name `name`, such as `java.util.Map.Entry`.
pub(super) fn class(name: &str) -> Option<Class> {
    CLASSES.get(name).copied()
}

/// A member of a class: its line without the modifiers.
struct Member {
    since: u8,
    is_protected: bool,
    is_static: bool,
    is_abstract: bool,
    /// The member's own type parameters, `<` and `>` included.
    vars: &'static str,
    name: &'static str,
    /// What follows the name: ` type` or `(parameters)type`.
    rest: &'static str,
}

impl Class {
    pub(super) fn kind(self) -> &'static str {
        self.header.split(' ').next().unwrap_or_default()
    }

    fn name(self) -> &'static str {
        let name = self.header.split(' ').nth(1).unwrap_or_default();
        name.split('<').next().unwrap_or(name)
    }

    /// The type parameters, each with its first bound.
    pub(super) fn vars(self) -> Vec<(Rc<str>, Type)> {
        let mut parser = self.after_name();
        parser.vars(&[])
    }

    /// The supertypes that the declaration names.
    pub(super) fn supertypes(self) -> Vec<Type> {
        let mut parser = self.after_name();
        let vars = names(&parser.vars(&[]));
        let mut supertypes = Vec::new();
        while parser.eat(' ') {
            supertypes.push(parser.ty(&vars));
        }
        supertypes
    }

    fn after_name(self) -> Parser {
        let mut parser = Parser { rest: self.header };
        parser.take_while(|c| c != ' ');
        parser.eat(' ');
        parser.take_while(|c| !matches!(c, ' ' | '<'));
        parser
    }

    fn members(self) -> impl Iterator<Item = Member> {
        self.members.lines().map(|line| {
            let mut parser = Parser { rest: &line[1..] };
            let since = parser.take_while(|c| c.is_ascii_digit());
            parser.eat(' ');
            let is_protected = parser.eat_word("protected ");
            let is_static = parser.eat_word("static ");
            let is_abstract = parser.eat_word("abstract ");
            let before = parser.rest;
            if parser.rest.starts_with('<') {
                let mut depth = 0;
                parser.take_while(|c| {
                    depth += i32::from(c == '<') - i32::from(c == '>');
                    depth > 0
                });
                parser.eat('>');
            }
            let vars = &before[..before.len() - parser.rest.len()];
            let name = parser.take_while(|c| !matches!(c, ' ' | '('));
            Member {
                since: since.parse().unwrap_or(0),
                is_protected,
                is_static,
                is_abstract,
                vars,
                name,
                rest: parser.rest,
            }
        })
    }

    /// The type of the field `name`, and whether it is static.
    pub(super) fn field(self, name: &str) -> Option<(Type, bool)> {
        self.members()
            .find(|member| member.name == name && member.rest.starts_with(' '))
            .map(|member| {
                let mut parser = Parser {
                    rest: &member.rest[1..],
                };
                (parser.ty(&names(&self.vars())), member.is_static)
            })
    }

    /// The version of Java that the class is new in; 0 for one that is older
    /// than Java 9.
    pub(super) fn since(self) -> u8 {
        self.since
    }

    /// The names of the constants, if this is an enum.
    pub(super) fn constants(self) -> Vec<&'static str> {
        if self.kind() != "enum" {
            return Vec::new();
        }
        let class = self.header.split(' ').nth(1);
        self.members()
            .filter(|member| member.is_static && member.rest.strip_prefix(' ') == class)
            .map(|member| member.name)
            .collect()
    }

    /// The methods this class declares itself, all of them or those called
    /// `name`; constructors are called `new`.
    pub(super) fn methods(self, name: Option<&str>) -> Vec<Method> {
        let own = names(&self.vars());
        let owner: Rc<str> = self.name().into();
        self.members()
            .filter(|member| match name {
                Some(name) => member.name == name && member.rest.starts_with('('),
                None => member.name != "new" && member.rest.starts_with('('),
            })
            .map(|member| {
                let vars = Parser { rest: member.vars }.vars(&own);
                let mut known = own.clone();
                known.extend(names(&vars));
                let mut parser = Parser { rest: member.rest };
                let mut params = Vec::new();
                let mut is_varargs = false;
                parser.eat('(');
                while !parser.eat(')') {
                    let param = parser.ty(&known);
                    is_varargs = parser.eat_word("...");
                    params.push(if is_varargs { param.array() } else { param });
                    parser.eat(',');
                }
                let returns = if parser.rest.is_empty() {
                    Type::Unknown
                } else {
                    parser.ty(&known)
                };
                Method {
                    name: member.name.into(),
                    owner: owner.clone(),
                    since: member.since,
                    is_public: !member.is_protected,
                    is_static: member.is_static,
                    node: None,
                    is_abstract: member.is_abstract,
                    is_varargs,
                    vars,
                    params,
                    returns,
                }
            })
            .collect()
    }
}

fn names(vars: &[(Rc<str>, Type)]) -> Vec<Rc<str>> {
    vars.iter().map(|(name, _)| name.clone()).collect()
}

struct Parser {
    rest: &'static str,
}

impl Parser {
    fn eat(&mut self, c: char) -> bool {
        let rest = self.rest.strip_prefix(c);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    fn eat_word(&mut self, word: &str) -> bool {
        let rest = self.rest.strip_prefix(word);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    fn take_while(&mut self, accept: impl FnMut(char) -> bool) -> &'static str {
        let rest = self.rest.trim_start_matches(accept);
        let taken = &self.rest[..self.rest.len() - rest.len()];
        self.rest = rest;
        taken
    }

    /// `<T:Number,U>`, or nothing.
    fn vars(&mut self, outer: &[Rc<str>]) -> Vec<(Rc<str>, Type)> {
        let mut vars: Vec<(Rc<str>, Type)> = Vec::new();
        if !self.eat('<') {
            return vars;
        }
        let mut known = outer.to_vec();
        while !self.eat('>') && !self.rest.is_empty() {
            let name: Rc<str> = self.take_while(|c| c.is_alphanumeric() || c == '_').into();
            known.push(name.clone());
            let bound = if self.eat(':') {
                self.ty(&known)
            } else {
                Type::object()
            };
            vars.push((name, bound));
            self.eat(',');
        }
        vars
    }

    /// A type, in which the names `vars` are type parameters.
    fn ty(&mut self, vars: &[Rc<str>]) -> Type {
        if self.eat('?') {
            return Type::Any;
        }
        if self.eat('+') {
            return Type::Extends(Box::new(self.ty(vars)));
        }
        if self.eat('-') {
            return Type::Super(Box::new(self.ty(vars)));
        }
        let end = self
            .rest
            .find(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '$' | '.'))
            .unwrap_or(self.rest.len());
        // The dots of varargs are not part of the name before them.
        let name = self.rest[..end].trim_end_matches('.');
        self.rest = &self.rest[name.len()..];
        let mut args = Vec::new();
        if self.eat('<') {
            while !self.eat('>') && !self.rest.is_empty() {
                args.push(self.ty(vars));
                self.eat(',');
            }
        }
        let mut ty = if let Some(primitive) = super::primitive(name) {
            Type::Primitive(primitive)
        } else if let Some(var) = vars.iter().find(|var| &***var == name) {
            Type::Var(var.clone())
        } else if name.contains('.') || !CLASSES.contains_key(&*format!("java.lang.{name}")) {
            Type::Class(name.into(), args)
        } else {
            Type::Class(format!("java.lang.{name}").into(), args)
        };
        while self.eat_word("[]") {
            ty = ty.array();
        }
        ty
    }
}
