//! Rules about writing `this.` before the members of an object: where it
//! should be, and where it need not.

use std::collections::{HashMap, HashSet};

use weavejig_syntax::{
    Direction, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, child_token,
    next_significant_token,
};

use crate::frames::{self, Field, Frame, FrameKind, Frames, Local, TypeFrame};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// The name after a plain `this.` in a field access.
fn field_of_this(node: &SyntaxNode) -> Option<SyntaxToken> {
    if node.kind() != FIELD_ACCESS {
        return None;
    }
    this_of(node)?;
    ast::tokens(node)
        .filter(|token| token.kind() == IDENT)
        .last()
}

/// The `this` a field access or a method call is made on, if it is only
/// that and not `Outer.this`.
pub(super) fn this_of(node: &SyntaxNode) -> Option<SyntaxToken> {
    let receiver = ast::unparenthesized(&ast::receiver(node)?);
    if receiver.kind() != THIS_EXPR || receiver.children().next().is_some() {
        return None;
    }
    child_token(&receiver, THIS_KW)
}

// --- Where it is missing --------------------------------------------------------------

/// With a parameter of the same name in the way, `count = count + 1` does
/// not change the field `count`. Written `this.count`, a field is never
/// mistaken for a variable. By default only the first is reported.
pub(crate) struct RequireThis;

static REQUIRE_META: RuleMeta = RuleMeta::new(
    "require-this",
    "assignments that a variable catches in place of a field need `this.`",
)
.checkstyle("RequireThis")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "check-fields",
        default: OptionDefault::Bool(true),
        help: "whether to look at fields",
    },
    OptionSpec {
        name: "check-methods",
        default: OptionDefault::Bool(true),
        help: "whether to look at calls of methods; they are only reported with `validate-only-overlapping` off",
    },
    OptionSpec {
        name: "validate-only-overlapping",
        default: OptionDefault::Bool(true),
        help: "report only assignments to a variable that has the name of a field; if off, every use of a field or a method without `this.`",
    },
]);

/// What a method does with the names of its variables that shows it is not
/// the field that was meant.
#[derive(Default)]
struct Mentions {
    /// Those after `this.`: whoever wrote the method tells the two apart.
    after_this: HashSet<String>,
    /// Those in what is returned.
    returned: HashSet<String>,
}

impl Mentions {
    fn of(member: &SyntaxNode) -> Mentions {
        let mut mentions = Mentions::default();
        for node in member.descendants() {
            match node.kind() {
                RETURN_STMT => {
                    let names = node
                        .descendants_with_tokens()
                        .filter_map(|element| element.into_token())
                        .filter(|token| token.kind() == IDENT);
                    mentions
                        .returned
                        .extend(names.map(|token| token.text().to_string()));
                }
                FIELD_ACCESS | METHOD_CALL if this_of(&node).is_some() => {
                    let name = ast::tokens(&node)
                        .filter(|token| token.kind() == IDENT)
                        .last();
                    mentions
                        .after_this
                        .extend(name.map(|token| token.text().to_string()));
                }
                _ => {}
            }
        }
        mentions
    }
}

fn has_name(node: &SyntaxNode, name: &str) -> bool {
    node.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .any(|token| token.kind() == IDENT && token.text() == name)
}

/// Whether an assignment to the variable `name` takes its old value, and so
/// may have been meant for the field. Checkstyle does not count `-=` and
/// `|=`, and of local variables looks at `=` alone.
fn takes_old_value(assignment: &SyntaxNode, name: &str, local: Local) -> bool {
    match ast::operator(assignment).as_str() {
        "=" => assignment
            .children()
            .nth(1)
            .is_some_and(|value| has_name(&value, name)),
        "-=" | "|=" => false,
        _ => local == Local::Parameter,
    }
}

/// The assignment `usage` is the target of.
fn assignment_to(usage: &SyntaxNode) -> Option<SyntaxNode> {
    let mut target = usage.clone();
    while let Some(parent) = target.parent().filter(|parent| parent.kind() == PAREN_EXPR) {
        target = parent;
    }
    let assignment = target
        .parent()
        .filter(|parent| parent.kind() == ASSIGN_EXPR)?;
    (assignment.children().next().as_ref() == Some(&target)).then_some(assignment)
}

struct RequireThisCheck<'a> {
    only_overlapping: bool,
    /// By the methods they are of.
    mentions: HashMap<SyntaxNode, Mentions>,
    out: &'a mut Vec<Diagnostic>,
}

impl RequireThisCheck<'_> {
    fn report(&mut self, at: &SyntaxToken, what: &str, ty: &TypeFrame, own: bool, fix: bool) {
        let this = if own {
            "this.".to_string()
        } else {
            format!("{}.this.", ty.name)
        };
        let diagnostic = Diagnostic::new(
            &REQUIRE_META,
            at.text_range(),
            format!("{what} `{}` needs `{this}`", at.text()),
        );
        self.out.push(if fix {
            let edit = Edit::insert(at.text_range().start(), this.clone());
            diagnostic.with_fix(format!("add `{this}`"), vec![edit])
        } else {
            diagnostic
        });
    }

    fn field(&mut self, usage: &SyntaxNode, frames: &Frames) {
        let Some(name) = ast::name(usage) else {
            return;
        };
        let Some((ty, field, own)) = frames.type_with_field(name.text()) else {
            return;
        };
        let Some(member) = frames.member() else {
            return;
        };
        let in_static = matches!(member.kind, FrameKind::Member { is_static: true });
        // A resource that is a field as it stands cannot take `this.`
        // before Java 9.
        let is_resource = usage
            .parent()
            .is_some_and(|parent| parent.kind() == RESOURCE)
            && usage.prev_sibling().is_none();
        if field.is_static || in_static || is_resource {
            return;
        }
        match frames.variable(name.text()) {
            None if !self.only_overlapping => {
                let fix = own && !field.may_be_constant;
                self.report(&name, "the field", ty, own, fix);
            }
            Some((local, frame)) if self.is_mistaken(usage, &name, local, frame, member, field) => {
                self.report(&name, "to be the field,", ty, own, false);
            }
            _ => {}
        }
    }

    /// Whether `usage`, which is the variable `local`, is likely to be meant
    /// for the field.
    fn is_mistaken(
        &mut self,
        usage: &SyntaxNode,
        name: &SyntaxToken,
        local: Local,
        declared_in: &Frame,
        member: &Frame,
        field: Field,
    ) -> bool {
        let is_method = member.node.kind() == METHOD_DECL;
        let may_be_mistaken = matches!(local, Local::Parameter | Local::Variable)
            && !(field.is_final && !field.is_component)
            && !(field.is_component && is_method)
            && member
                .node
                .text_range()
                .contains_range(declared_in.node.text_range());
        let Some(assignment) = assignment_to(usage).filter(|_| may_be_mistaken) else {
            return false;
        };
        let takes_old_value = takes_old_value(&assignment, name.text(), local);
        let any_counts = !self.only_overlapping
            && local == Local::Parameter
            && is_method
            && ast::operator(&assignment) == "=";
        if !takes_old_value && !any_counts {
            return false;
        }
        let mentions = self
            .mentions
            .entry(member.node.clone())
            .or_insert_with(|| Mentions::of(&member.node));
        !mentions.after_this.contains(name.text())
            && !(takes_old_value && mentions.returned.contains(name.text()))
    }

    fn method(&mut self, call: &SyntaxNode, frames: &Frames) {
        let Some((name, arguments)) = ast::call(call) else {
            return;
        };
        if ast::receiver(call).is_some() {
            return;
        }
        let count = ast::arguments(&arguments).len();
        let mut own = true;
        for frame in frames.iter() {
            let FrameKind::Type(ty) = &frame.kind else {
                continue;
            };
            if let Some(methods) = ty.methods.get(name.text()) {
                let mut callable = methods.iter().filter(|m| m.parameters == count).peekable();
                if callable.peek().is_some() && callable.all(|method| !method.is_static) {
                    let in_static = frames.member().is_none_or(|member| {
                        matches!(member.kind, FrameKind::Member { is_static: true })
                    });
                    self.report(&name, "the call of", ty, own, own && !in_static);
                }
                return;
            }
            own = false;
        }
    }
}

impl Rule for RequireThis {
    fn meta(&self) -> &'static RuleMeta {
        &REQUIRE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let only_overlapping = ctx.options.bool("validate-only-overlapping");
        let fields = ctx.options.bool("check-fields");
        let methods = ctx.options.bool("check-methods") && !only_overlapping;
        let mut check = RequireThisCheck {
            only_overlapping,
            mentions: HashMap::new(),
            out,
        };
        frames::walk(ctx.root, |node, frames| match node.kind() {
            NAME_EXPR if fields => check.field(node, frames),
            METHOD_CALL if methods => check.method(node, frames),
            _ => {}
        });
    }
}

// --- Where it is not needed --------------------------------------------------------------

/// `this.count` says no more than `count`, unless a variable has the same
/// name. Where some fields of a group need it, as in most constructors, the
/// others may have it too.
pub(crate) struct RedundantThis;

static REDUNDANT_META: RuleMeta = RuleMeta::new(
    "redundant-this",
    "`this.` should only be written where a variable hides the field",
)
.checkstyle("RedundantThis")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-adjacent-to-required-this",
        default: OptionDefault::Bool(true),
        help: "allow a `this.` that is not needed in the same statement as one that is, and in the statements right before and after it",
    },
    OptionSpec {
        name: "check-methods",
        default: OptionDefault::Bool(false),
        help: "whether to look at calls of methods as well",
    },
]);

/// The statement a node is in, or the variable of one that declares
/// several. `None` for what is in no statement of its own class.
fn statement_of(node: &SyntaxNode) -> Option<SyntaxNode> {
    let mut variable = None;
    for node in node.ancestors() {
        match node.kind() {
            VARIABLE_DECLARATOR => variable = Some(node),
            CLASS_BODY => return None,
            LOCAL_VAR_DECL if !is_statement(&node) => variable = None,
            LOCAL_VAR_DECL => return variable.or(Some(node)),
            _ if is_statement(&node) => return Some(node),
            _ => {}
        }
    }
    None
}

fn is_statement(node: &SyntaxNode) -> bool {
    node.parent()
        .is_some_and(|parent| matches!(parent.kind(), BLOCK | SWITCH_GROUP))
        && node.kind() != CASE_LABEL
}

/// The statement right before or after another one, where every variable of
/// a declaration is one.
fn adjacent(statement: &SyntaxNode, direction: Direction) -> Option<SyntaxNode> {
    let next = |node: &SyntaxNode| {
        node.siblings(direction)
            .skip(1)
            .find(|sibling| sibling.kind() == VARIABLE_DECLARATOR || is_statement(sibling))
    };
    if statement.kind() == VARIABLE_DECLARATOR
        && let Some(variable) = next(statement)
    {
        return Some(variable);
    }
    let statement = match statement.kind() {
        VARIABLE_DECLARATOR => statement.parent()?,
        _ => statement.clone(),
    };
    let next = next(&statement)?;
    if next.kind() != LOCAL_VAR_DECL {
        return Some(next);
    }
    let mut variables = next
        .children()
        .filter(|child| child.kind() == VARIABLE_DECLARATOR);
    match direction {
        Direction::Next => variables.next(),
        Direction::Prev => variables.last(),
    }
}

/// Whether plain `name` would be a variable, or may be one.
fn is_hidden(frames: &Frames, name: &str) -> bool {
    frames.iter().any(|frame| frame.locals.contains_key(name))
}

/// Whether a member can do without `this.` for the compiler too. Not
/// everywhere is the short name allowed: in an initializer not before the
/// field is declared, and not in a lambda in a constructor before the field
/// has a value.
fn can_go(this: &SyntaxToken, frames: &Frames) -> bool {
    let Some(member) = frames.member() else {
        return false;
    };
    let is_plain = this
        .parent()
        .and_then(|this| this.parent())
        .is_some_and(|parent| parent.kind() != PAREN_EXPR);
    is_plain
        && match member.node.kind() {
            METHOD_DECL => true,
            CONSTRUCTOR_DECL => !frames
                .iter()
                .take_while(|frame| frame.node != member.node)
                .any(|frame| frame.node.kind() == LAMBDA_EXPR),
            _ => false,
        }
}

/// The fix that leaves `this.` out.
fn without_this(diagnostic: Diagnostic, this: &SyntaxToken) -> Diagnostic {
    let Some(dot) = next_significant_token(this).filter(|dot| dot.kind() == DOT) else {
        return diagnostic;
    };
    // Whatever is between them and the name goes too, if it is no comment.
    let mut end = dot.text_range().end();
    if let Some(space) = dot.next_token().filter(|next| next.kind() == WHITESPACE) {
        end = space.text_range().end();
    }
    let is_dot_next = this.text_range().end() == dot.text_range().start();
    if !is_dot_next {
        return diagnostic;
    }
    let range = TextRange::new(this.text_range().start(), end);
    diagnostic.with_fix("remove `this.`", vec![Edit::delete(range)])
}

/// A `this.` that is not needed.
struct Redundant {
    diagnostic: Diagnostic,
    statement: Option<SyntaxNode>,
}

impl Rule for RedundantThis {
    fn meta(&self) -> &'static RuleMeta {
        &REDUNDANT_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let methods = ctx.options.bool("check-methods");
        let mut redundant = Vec::new();
        // The statements with a `this.` that is needed.
        let mut required = HashSet::new();
        frames::walk(ctx.root, |node, frames| {
            let is_call = node.kind() == METHOD_CALL;
            let name = match node.kind() {
                METHOD_CALL if methods => ast::call(node).map(|(name, _)| name),
                _ => field_of_this(node),
            };
            let (Some(name), Some(this)) = (name, this_of(node)) else {
                return;
            };
            if !is_call && is_hidden(frames, name.text()) {
                required.extend(statement_of(node));
                return;
            }
            let what = if is_call { "method" } else { "field" };
            let mut diagnostic = Diagnostic::new(
                &REDUNDANT_META,
                this.text_range(),
                format!(
                    "`this.` is not needed: no variable has the name of the {what} `{}`",
                    name.text()
                ),
            );
            // `this.<T>m()` and `this.yield()` cannot be written without it.
            let needs_this =
                name.text() == "yield" || node.children().any(|child| child.kind() == TYPE_ARGS);
            if !needs_this && can_go(&this, frames) {
                diagnostic = without_this(diagnostic, &this);
            }
            redundant.push(Redundant {
                diagnostic,
                statement: statement_of(node),
            });
        });
        let allow_adjacent = ctx.options.bool("allow-adjacent-to-required-this");
        let is_adjacent = |statement: &SyntaxNode| {
            required.contains(statement)
                || [Direction::Prev, Direction::Next]
                    .into_iter()
                    .filter_map(|direction| adjacent(statement, direction))
                    .any(|other| required.contains(&other))
        };
        out.extend(
            redundant
                .into_iter()
                .filter(|this| {
                    !(allow_adjacent && this.statement.as_ref().is_some_and(is_adjacent))
                })
                .map(|this| this.diagnostic),
        );
    }
}
