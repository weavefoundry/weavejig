//! The types of expressions.

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node, child_token};

use super::{MAX_DEPTH, Provisional, Type, Types, key};
use crate::ast;

impl Types {
    /// The type of an expression.
    pub(crate) fn of(&self, expr: &SyntaxNode) -> Type {
        let expr = ast::unparenthesized(expr);
        // What asks for its own type on the way does not get an answer.
        self.open
            .ask(&self.exprs, self.memos(), key(&expr), Type::Unknown, || {
                let depth = self.depth.get();
                if depth >= MAX_DEPTH {
                    self.open.give_up();
                    return Type::Unknown;
                }
                self.depth.set(depth + 1);
                let ty = self.compute(&expr);
                self.depth.set(depth);
                ty
            })
    }

    /// Every kind of question that the search for a type may ask.
    pub(super) fn memos(&self) -> [&dyn Provisional; 2] {
        [&self.exprs, &self.calls]
    }

    fn compute(&self, expr: &SyntaxNode) -> Type {
        let first = || {
            expr.children()
                .next()
                .map_or(Type::Unknown, |child| self.of(&child))
        };
        match expr.kind() {
            LITERAL => literal(expr),
            NAME_EXPR => ast::name(expr)
                .and_then(|name| self.variable(expr, name.text()))
                .map_or(Type::Unknown, |variable| variable.ty),
            FIELD_ACCESS => self.field_access(expr),
            METHOD_CALL => self.call_type(expr),
            THIS_EXPR => match expr.children().next() {
                Some(class) => self.this_of(&self.named(expr, &ast::compact(&class))),
                None => self.this_at(expr),
            },
            SUPER_EXPR => match self.this_at(expr) {
                // The superclass, which comes before the interfaces.
                Type::Unknown => Type::Unknown,
                this => self
                    .supertypes(&this)
                    .into_iter()
                    .find(|ty| self.kind(ty) != Some("interface"))
                    .unwrap_or_else(Type::object),
            },
            NEW_EXPR => {
                if child_node(expr, CLASS_BODY).is_some() {
                    return self.declared_by(expr);
                }
                let ty = self.instance_type(expr);
                if ty.args().contains(&Type::Unknown) {
                    return self.call_type(expr);
                }
                ty
            }
            ARRAY_CREATION_EXPR => {
                let Some(element) = ast::declared_type(expr) else {
                    return Type::Unknown;
                };
                let dims = ast::tokens(expr)
                    .filter(|token| token.kind() == L_BRACK)
                    .count()
                    + expr
                        .children()
                        .filter(|child| child.kind() == DIM_EXPR)
                        .count();
                (0..dims).fold(self.written(&element), |ty, _| ty.array())
            }
            ARRAY_ACCESS => match first() {
                Type::Array(element) => *element,
                _ => Type::Unknown,
            },
            CAST_EXPR => ast::declared_type(expr).map_or(Type::Unknown, |ty| self.written(&ty)),
            PREFIX_EXPR => match ast::operator(expr).as_str() {
                "!" => Type::Primitive("boolean"),
                "++" | "--" => first(),
                _ => promoted(&first()),
            },
            POSTFIX_EXPR | ASSIGN_EXPR => first(),
            BINARY_EXPR => self.binary(expr),
            INSTANCEOF_EXPR => Type::Primitive("boolean"),
            CONDITIONAL_EXPR => {
                let mut branches = expr.children().skip(1);
                match (branches.next(), branches.next()) {
                    (Some(then), Some(other)) => self.either(&then, &other),
                    _ => Type::Unknown,
                }
            }
            CLASS_LITERAL => {
                let named = match ast::declared_type(expr) {
                    Some(ty) => self.written(&ty),
                    None => expr.children().next().map_or(Type::Unknown, |class| {
                        self.named(expr, &ast::compact(&class))
                    }),
                };
                Type::Class("java.lang.Class".into(), vec![named.boxed()])
            }
            SWITCH_EXPR => self.switch(expr),
            _ => Type::Unknown,
        }
    }

    fn this_at(&self, site: &SyntaxNode) -> Type {
        ast::enclosing_type(site).map_or(Type::Unknown, |class| self.declared_by(&class))
    }

    /// The type of `this` in a class: with its own type parameters.
    fn this_of(&self, class: &Type) -> Type {
        self.declaration(class)
            .map_or_else(|| class.clone(), |node| self.declared_by(node))
    }

    /// The type an expression names, if it is a class and not a variable.
    pub(crate) fn class_named(&self, expr: &SyntaxNode) -> Option<Type> {
        if !matches!(expr.kind(), NAME_EXPR | FIELD_ACCESS) {
            return None;
        }
        let name = ast::compact(expr);
        let first = name.split('.').next()?;
        // `this.x` and calls have no first name to be a class.
        let mut start = expr.clone();
        while start.kind() == FIELD_ACCESS {
            start = ast::receiver(&start)?;
        }
        if start.kind() != NAME_EXPR || self.variable(&start, first).is_some() {
            return None;
        }
        if expr.kind() == FIELD_ACCESS && self.referenced(expr).is_some() {
            return None;
        }
        let ty = self.named(expr, &name);
        // An unknown name is that of a class if it looks like one.
        let simple = name.rsplit('.').next()?;
        (self.is_declared(&ty) || simple.starts_with(char::is_uppercase)).then_some(ty)
    }

    /// The declaration of the field or variable that a name or field access
    /// stands for.
    pub(crate) fn referenced(&self, expr: &SyntaxNode) -> Option<super::Variable> {
        let expr = ast::unparenthesized(expr);
        match expr.kind() {
            NAME_EXPR => self.variable(&expr, ast::name(&expr)?.text()),
            FIELD_ACCESS => {
                let name = ast::tokens(&expr)
                    .filter(|token| token.kind() == IDENT)
                    .last()?;
                let receiver = ast::receiver(&expr)?;
                let owner = match self.class_named(&receiver) {
                    Some(class) => self.this_of(&class),
                    None => self.of(&receiver),
                };
                self.field(&owner, name.text())
            }
            _ => None,
        }
    }

    /// Whether the compiler knows the value of an expression: a literal, a
    /// `final` variable that is given one where it is declared, or what is
    /// computed from these.
    pub(crate) fn is_constant(&self, expr: &SyntaxNode) -> bool {
        self.is_constant_within(expr, 0)
    }

    fn is_constant_within(&self, expr: &SyntaxNode, depth: usize) -> bool {
        let expr = ast::unparenthesized(expr);
        let is_plain = |ty: &Type| ty.is_primitive() || ty.is_string();
        match expr.kind() {
            _ if depth > 20 => false,
            LITERAL => !ast::is_literal(&expr, NULL_KW),
            CAST_EXPR => {
                ast::declared_type(&expr).is_some_and(|ty| is_plain(&self.written(&ty)))
                    && expr
                        .children()
                        .last()
                        .is_some_and(|value| self.is_constant_within(&value, depth + 1))
            }
            PREFIX_EXPR if matches!(&*ast::operator(&expr), "++" | "--") => false,
            BINARY_EXPR | PREFIX_EXPR | CONDITIONAL_EXPR => expr
                .children()
                .all(|operand| self.is_constant_within(&operand, depth + 1)),
            NAME_EXPR | FIELD_ACCESS => {
                let is_on_class = expr.kind() == NAME_EXPR
                    || ast::receiver(&expr)
                        .is_some_and(|receiver| self.class_named(&receiver).is_some());
                if !is_on_class {
                    return false;
                }
                let Some(variable) = self.referenced(&expr) else {
                    return false;
                };
                let Some(declarator) = variable.node else {
                    // The static fields of the JDK are.
                    return is_plain(&variable.ty);
                };
                let is_final = declarator.kind() == VARIABLE_DECLARATOR
                    && declarator.parent().is_some_and(|declaration| {
                        ast::has_modifier(&declaration, FINAL_KW)
                            || ast::owner(&declaration).is_some_and(|ty| ast::is_interface(&ty))
                    });
                is_final
                    && is_plain(&variable.ty)
                    && crate::flow::initializer(&declarator)
                        .is_some_and(|value| self.is_constant_within(&value, depth + 1))
            }
            _ => false,
        }
    }

    fn field_access(&self, expr: &SyntaxNode) -> Type {
        self.referenced(expr)
            .map_or(Type::Unknown, |variable| variable.ty)
    }

    fn binary(&self, expr: &SyntaxNode) -> Type {
        let operator = ast::operator(expr);
        match operator.as_str() {
            "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||" => {
                return Type::Primitive("boolean");
            }
            _ => {}
        }
        // `a + b + c + …` nests as deep as it is long.
        let mut operands = Vec::new();
        let mut left = expr.clone();
        while left.kind() == BINARY_EXPR && ast::operator(&left) == operator {
            let mut children = left.children();
            let (Some(first), Some(second)) = (children.next(), children.next()) else {
                return Type::Unknown;
            };
            operands.push(second);
            left = first;
        }
        let mut ty = self.of(&left);
        let shifts = matches!(operator.as_str(), "<<" | ">>" | ">>>");
        if shifts {
            return promoted(&ty);
        }
        for operand in operands.iter().rev() {
            if operator == "+" && ty.is_string() {
                return ty;
            }
            let other = self.of(operand);
            ty = if operator == "+" && other.is_string() {
                other
            } else if matches!(operator.as_str(), "&" | "|" | "^")
                && (ty.unboxed() == Some("boolean") || other.unboxed() == Some("boolean"))
            {
                Type::Primitive("boolean")
            } else {
                binary_promoted(&ty, &other)
            };
        }
        ty
    }

    /// The type of `… ? then : other`.
    fn either(&self, then: &SyntaxNode, other: &SyntaxNode) -> Type {
        let (a, b) = (self.of(then), self.of(other));
        if a == b {
            return a;
        }
        match (a.unboxed(), b.unboxed()) {
            (Some("boolean"), Some("boolean")) => return Type::Primitive("boolean"),
            (Some(one), Some(two)) if one != "boolean" && two != "boolean" => {
                // A constant that fits takes the type of the other.
                for (constant, narrow) in [(then, two), (other, one)] {
                    if matches!(narrow, "byte" | "short" | "char")
                        && ast::is_literal(&ast::unparenthesized(constant), INT_LITERAL)
                    {
                        return Type::Primitive(narrow);
                    }
                }
                if one == two {
                    return Type::Primitive(one);
                }
                if matches!((one, two), ("byte", "short") | ("short", "byte")) {
                    return Type::Primitive("short");
                }
                return binary_promoted(&a, &b);
            }
            _ => {}
        }
        self.common(&a.boxed(), &b.boxed())
    }

    /// The type two types have in common, where that is one of them.
    pub(super) fn common(&self, a: &Type, b: &Type) -> Type {
        match (a, b) {
            (Type::Null, other) | (other, Type::Null) => other.clone(),
            _ if self.is_subtype(a, b) == Some(true) => self.with_common_args(b, a),
            _ if self.is_subtype(b, a) == Some(true) => self.with_common_args(a, b),
            _ => Type::Unknown,
        }
    }

    fn switch(&self, expr: &SyntaxNode) -> Type {
        let Some(block) = child_node(expr, SWITCH_BLOCK) else {
            return Type::Unknown;
        };
        let mut results = Vec::new();
        for rule in block.children().filter(|rule| rule.kind() == SWITCH_RULE) {
            let result = rule
                .children()
                .find(|child| child.kind() == EXPR_STMT)
                .and_then(|statement| statement.children().next());
            results.extend(result);
        }
        let yields = block.descendants().filter(|node| {
            node.kind() == YIELD_STMT
                && node
                    .ancestors()
                    .find(|outer| outer.kind() == SWITCH_EXPR)
                    .is_some_and(|outer| outer == *expr)
        });
        results.extend(yields.filter_map(|statement| statement.children().next()));
        let mut types = results.iter().map(|result| self.of(result));
        let Some(first) = types.next() else {
            return Type::Unknown;
        };
        types.fold(first, |ty, other| {
            if ty == other {
                ty
            } else if ty.is_numeric() && other.is_numeric() {
                binary_promoted(&ty, &other)
            } else {
                self.common(&ty.boxed(), &other.boxed())
            }
        })
    }

    /// Whether an expression has the value `null` written out.
    pub(crate) fn is_null(expr: &SyntaxNode) -> bool {
        ast::is_literal(&ast::unparenthesized(expr), NULL_KW)
    }

    /// The type a `new` makes an instance of.
    pub(super) fn instance_type(&self, new: &SyntaxNode) -> Type {
        let Some(written) = ast::declared_type(new) else {
            return Type::Unknown;
        };
        let mut ty = self.written(&written);
        // `outer.new Inner()` names a member of the class of `outer`.
        if let Some(outer) = ast::receiver(new).filter(|_| child_token(new, DOT).is_some())
            && let Type::Class(outer, _) = self.of(&outer)
            && let Some(inner) = self.member_class(&outer, &ast::compact(&written))
        {
            ty = Type::Class(inner, ty.args().to_vec());
        }
        ty
    }
}

fn literal(expr: &SyntaxNode) -> Type {
    let Some(token) = ast::literal(expr) else {
        return Type::Unknown;
    };
    let text = token.text();
    match token.kind() {
        INT_LITERAL if text.ends_with(['l', 'L']) => Type::Primitive("long"),
        INT_LITERAL => Type::Primitive("int"),
        FLOAT_LITERAL if text.ends_with(['f', 'F']) => Type::Primitive("float"),
        FLOAT_LITERAL => Type::Primitive("double"),
        CHAR_LITERAL => Type::Primitive("char"),
        STRING_LITERAL | TEXT_BLOCK => Type::string(),
        TRUE_KW | FALSE_KW => Type::Primitive("boolean"),
        NULL_KW => Type::Null,
        _ => Type::Unknown,
    }
}

/// What arithmetic on one operand makes of its type.
pub(crate) fn promoted(ty: &Type) -> Type {
    match ty.unboxed() {
        Some("byte" | "short" | "char") => Type::Primitive("int"),
        Some(name @ ("int" | "long" | "float" | "double")) => Type::Primitive(name),
        _ => Type::Unknown,
    }
}

/// The type in which arithmetic on two operands is done.
pub(crate) fn binary_promoted(a: &Type, b: &Type) -> Type {
    let (Type::Primitive(a), Type::Primitive(b)) = (promoted(a), promoted(b)) else {
        return Type::Unknown;
    };
    ["double", "float", "long", "int"]
        .into_iter()
        .find(|wide| a == *wide || b == *wide)
        .map_or(Type::Unknown, Type::Primitive)
}
