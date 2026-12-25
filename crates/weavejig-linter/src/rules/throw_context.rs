//! The rule about what an exception thrown in a `catch` block says.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, child_node};

use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// An exception thrown in a `catch` block is given one of the values that
/// were at hand, such as the name of the file that could not be read: they
/// are what the exception that was caught does not know.
///
/// The variables at hand are those of the method around the `catch` block,
/// wherever in it they are declared, the parameters of the lambdas around
/// it, and the fields of the class and, for an inner class, of the class
/// around that. Not among them are what the block declares itself, the
/// caught exception, and, in a static method, the fields of the object.
/// Where there are none, there is nothing to say. A variable of the block
/// that is made from one at hand, as in `var text = "no " + name;`, is as
/// good as that one.
///
/// A variable counts as given if its name is anywhere in the arguments.
/// Only `throw new` is looked at.
pub(crate) struct ExceptionThrowShouldUseContext;

static META: RuleMeta = RuleMeta::new(
    "exception-throw-should-use-context",
    "an exception thrown in a `catch` block should say which values led to it",
)
.checkstyle("ExceptionThrowShouldUseContext")
.opt_in();

/// The first and the last place where something is declared.
type Places = (TextSize, TextSize);

/// The names of some variables, with the places they are declared at.
#[derive(Default)]
struct Variables {
    named: HashMap<String, Places>,
    any: Option<Places>,
}

impl Variables {
    fn add(&mut self, name: &str, at: TextSize) {
        let widened = |places: Option<Places>| match places {
            Some((first, last)) => (first.min(at), last.max(at)),
            None => (at, at),
        };
        let known = self.named.get(name).copied();
        self.named.insert(name.to_string(), widened(known));
        self.any = Some(widened(self.any));
    }

    fn add_named(&mut self, node: &SyntaxNode) {
        if let Some(name) = ast::name(node) {
            self.add(name.text(), name.text_range().start());
        }
    }

    /// Whether one of the variables is declared outside of `block`.
    fn has_any_outside(&self, block: TextRange) -> bool {
        self.any.is_some_and(|places| is_outside(places, block))
    }

    /// Whether a variable of this name is declared outside of `block`.
    fn has_outside(&self, name: &str, block: TextRange) -> bool {
        self.named
            .get(name)
            .is_some_and(|places| is_outside(*places, block))
    }
}

fn is_outside((first, last): Places, block: TextRange) -> bool {
    first < block.start() || last >= block.end()
}

/// What a method, or the body of a lambda, declares: its parameters, and
/// every variable in it but those of the classes declared in it.
fn declared_in(node: &SyntaxNode) -> Variables {
    let mut variables = Variables::default();
    // A compact constructor has the components of the record.
    let has_params = child_node(node, PARAM_LIST).is_some();
    let record = ast::owner(node).filter(|ty| ty.kind() == RECORD_DECL);
    let params = match record.filter(|_| node.kind() == CONSTRUCTOR_DECL && !has_params) {
        Some(record) => ast::params(&record),
        // The parameter of `x -> …` is in no list.
        None if node.kind() == LAMBDA_EXPR => child_node(node, PARAM)
            .into_iter()
            .chain(ast::params(node))
            .collect(),
        None => ast::params(node),
    };
    for param in params {
        variables.add_named(&param);
    }
    let mut skipped_to = node.text_range().start();
    for node in node.descendants() {
        if node.text_range().start() < skipped_to {
            continue;
        }
        match node.kind() {
            kind if kind.is_type_decl() => skipped_to = node.text_range().end(),
            VARIABLE_DECLARATOR | TYPE_PATTERN => variables.add_named(&node),
            // `try (in)` is as good as `try (var in = …)`.
            RESOURCE => match child_node(&node, NAME_EXPR) {
                Some(named) if ast::name(&node).is_none() => variables.add_named(&named),
                _ => variables.add_named(&node),
            },
            _ => {}
        }
    }
    variables
}

/// The fields a type declares, without the components of a record.
fn fields_of(ty: &SyntaxNode, only_static: bool) -> Variables {
    let mut variables = Variables::default();
    let fields = child_node(ty, CLASS_BODY)
        .into_iter()
        .flat_map(|body| body.children())
        .filter(|member| member.kind() == FIELD_DECL)
        .filter(|field| !only_static || ast::has_modifier(field, STATIC_KW));
    for field in fields {
        for declarator in field.children() {
            if declarator.kind() == VARIABLE_DECLARATOR {
                variables.add_named(&declarator);
            }
        }
    }
    variables
}

/// The type around a node that is not an annotation type.
fn type_around(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors().skip(1).find(|node| {
        matches!(
            node.kind(),
            CLASS_DECL | INTERFACE_DECL | ENUM_DECL | RECORD_DECL
        )
    })
}

/// What methods and types declare, so that each is read only once.
#[derive(Default)]
struct Declarations {
    locals: HashMap<SyntaxNode, Rc<Variables>>,
    fields: HashMap<(SyntaxNode, bool), Rc<Variables>>,
}

impl Declarations {
    fn locals(&mut self, node: &SyntaxNode) -> Rc<Variables> {
        let known = self.locals.entry(node.clone());
        Rc::clone(known.or_insert_with(|| Rc::new(declared_in(node))))
    }

    fn fields(&mut self, ty: SyntaxNode, only_static: bool) -> Rc<Variables> {
        let known = self.fields.entry((ty.clone(), only_static));
        Rc::clone(known.or_insert_with(|| Rc::new(fields_of(&ty, only_static))))
    }

    /// The variables of what is around a `catch` clause.
    fn around(&mut self, catch: &SyntaxNode) -> Vec<Rc<Variables>> {
        let mut found = Vec::new();
        let mut is_static = false;
        for node in catch.ancestors().skip(1) {
            match node.kind() {
                LAMBDA_EXPR => found.push(self.locals(&node)),
                METHOD_DECL | CONSTRUCTOR_DECL => {
                    found.push(self.locals(&node));
                    is_static = ast::has_modifier(&node, STATIC_KW);
                    break;
                }
                CLASS_BODY => break,
                _ => {}
            }
        }
        let Some(ty) = type_around(catch) else {
            return found;
        };
        // The fields of the class around are at hand too, if there is an
        // object of it.
        let is_inner = ty.kind() == CLASS_DECL
            && ty
                .parent()
                .is_some_and(|parent| parent.kind() == CLASS_BODY)
            && !ast::has_modifier(&ty, STATIC_KW);
        if is_inner
            && !is_static
            && let Some(outer) = type_around(&ty)
        {
            found.push(self.fields(outer, false));
        }
        found.push(self.fields(ty, is_static));
        found
    }
}

/// The names in the code of a node.
fn names_in(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> {
    node.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == IDENT)
}

/// What is at hand in a `catch` clause.
struct AtHand {
    clause: TextRange,
    /// The name of the caught exception, which hides a variable outside
    /// that is called the same.
    caught: String,
    around: Vec<Rc<Variables>>,
    /// The variables of the block itself that are made from others at hand.
    made: HashSet<String>,
}

impl AtHand {
    fn of(catch: &SyntaxNode, declarations: &mut Declarations) -> AtHand {
        let mut at_hand = AtHand {
            clause: catch.text_range(),
            caught: child_node(catch, PARAM)
                .map(|param| ast::name_text(&param))
                .unwrap_or_default(),
            around: declarations.around(catch),
            made: HashSet::new(),
        };
        let declarators = child_node(catch, BLOCK)
            .into_iter()
            .flat_map(|block| block.children())
            .filter(|statement| statement.kind() == LOCAL_VAR_DECL)
            .flat_map(|declaration| declaration.children())
            .filter(|child| child.kind() == VARIABLE_DECLARATOR);
        for declarator in declarators {
            if declarator
                .children()
                .any(|value| at_hand.is_used_in(&value))
            {
                at_hand.made.insert(ast::name_text(&declarator));
            }
        }
        at_hand
    }

    fn is_empty(&self) -> bool {
        !self
            .around
            .iter()
            .any(|variables| variables.has_any_outside(self.clause))
    }

    fn is_used_in(&self, node: &SyntaxNode) -> bool {
        names_in(node).any(|name| {
            let name = name.text();
            let is_outside = || {
                self.around
                    .iter()
                    .any(|variables| variables.has_outside(name, self.clause))
            };
            name != self.caught && (self.made.contains(name) || is_outside())
        })
    }
}

/// The `catch` clause a statement belongs to: not one around the lambda or
/// the class it is in.
fn catch_around(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors()
        .take_while(|node| node.kind() != LAMBDA_EXPR && !node.kind().is_type_decl())
        .find(|node| node.kind() == CATCH_CLAUSE)
}

impl Rule for ExceptionThrowShouldUseContext {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let mut declarations = Declarations::default();
        let mut clauses: HashMap<SyntaxNode, AtHand> = HashMap::new();
        for throw in ctx.root.descendants() {
            if throw.kind() != THROW_STMT {
                continue;
            }
            // `outer.new Failure()` is not looked at.
            let Some((list, catch)) = child_node(&throw, NEW_EXPR)
                .filter(|new| {
                    new.first_token()
                        .is_some_and(|first| first.kind() == NEW_KW)
                })
                .and_then(|new| child_node(&new, ARG_LIST))
                .zip(catch_around(&throw))
            else {
                continue;
            };
            let at_hand = clauses
                .entry(catch)
                .or_insert_with_key(|catch| AtHand::of(catch, &mut declarations));
            if !at_hand.is_empty() && !at_hand.is_used_in(&list) {
                out.push(Diagnostic::new(
                    &META,
                    throw.text_range(),
                    "the exception does not say which values led to it: give it a variable that is at hand",
                ));
            }
        }
    }
}
