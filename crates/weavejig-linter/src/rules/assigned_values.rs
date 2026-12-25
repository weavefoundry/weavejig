//! Rules about what becomes of the values that variables are given: ones
//! that are never read, and fields that need not be fields, or need not
//! change. They ask [`crate::flow`].

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange};

use super::unused;
use crate::flow::{self, Assigned, Assignment, Kind, Variable};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes};

// --- Unused assignments -------------------------------------------------------

/// A value that is never read was computed for nothing, and may be a sign
/// that the wrong variable is read, or assigned.
pub(crate) struct UnusedAssignment;

static UNUSED_META: RuleMeta = RuleMeta::new(
    "unused-assignment",
    "a value given to a variable should be read before it is overwritten",
)
.pmd("bestpractices", "UnusedAssignment")
.opt_in()
.options(&[
    OptionSpec {
        name: "check-unused-prefix-increment",
        default: OptionDefault::Bool(false),
        help: "report `++x` too where only the value of the expression is used",
    },
    OptionSpec {
        name: "report-unused-variables",
        default: OptionDefault::Bool(false),
        help: "report variables and parameters that are never used at all, too",
    },
]);

impl Rule for UnusedAssignment {
    fn meta(&self) -> &'static RuleMeta {
        &UNUSED_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let flow = ctx.flow();
        for assignment in &flow.assignments {
            if assignment.is_read {
                continue;
            }
            let variable = &flow.variables[assignment.variable];
            let Some(message) = complaint(assignment, variable, ctx) else {
                continue;
            };
            if unused::is_marked_unused(&assignment.node) {
                continue;
            }
            out.push(Diagnostic::new(&UNUSED_META, place(assignment), message));
        }
    }
}

/// What to say about a value that is never read, if anything.
fn complaint(assignment: &Assignment, variable: &Variable, ctx: &Context<'_>) -> Option<String> {
    let name = ast::name_text(&variable.node);
    let fate = if assignment.is_overwritten {
        "overwritten before it is read"
    } else {
        "never read"
    };
    if !assignment.is_initial {
        // Another thread may read it in the meantime.
        let is_volatile = variable.kind == Kind::Field
            && variable
                .node
                .parent()
                .is_some_and(|declaration| ast::has_modifier(&declaration, VOLATILE_KW));
        if is_volatile {
            return None;
        }
        if !assignment.is_overwritten && unused::is_meant_unused(&name) {
            return None;
        }
        let node = &assignment.node;
        if node.kind() == ASSIGN_EXPR {
            return Some(format!("the value assigned to `{name}` is {fate}"));
        }
        // `f(++x)` could be `f(x + 1)`, which is a matter of taste.
        let is_statement = node
            .parent()
            .is_none_or(|parent| matches!(parent.kind(), EXPR_STMT | FOR_STMT));
        let is_taste = node.kind() == PREFIX_EXPR && !is_statement;
        return (!is_taste || ctx.options.bool("check-unused-prefix-increment"))
            .then(|| format!("the new value of `{name}` is {fate}"));
    }
    if variable.kind == Kind::Given {
        return None;
    }
    if assignment.is_overwritten {
        return Some(format!("the value `{name}` starts with is {fate}"));
    }
    // The variable is never read, or assigned again.
    let is_reported =
        ctx.options.bool("report-unused-variables") && !unused::is_meant_unused(&name);
    is_reported.then(|| format!("`{name}` is never used"))
}

/// Where to report an assignment: at the value that is assigned.
fn place(assignment: &Assignment) -> TextRange {
    let node = &assignment.node;
    if assignment.is_initial {
        flow::initializer(node)
            .map(|value| value.text_range())
            .or_else(|| ast::name(node).map(|name| name.text_range()))
    } else if node.kind() == ASSIGN_EXPR {
        node.children().nth(1).map(|value| value.text_range())
    } else {
        None
    }
    .unwrap_or_else(|| node.text_range())
}

// --- Fields that could be local variables -------------------------------------

/// A field that every method gives a value before reading it holds nothing
/// from one call to the next, so it might as well be a local variable.
pub(crate) struct SingularField;

static SINGULAR_META: RuleMeta = RuleMeta::new(
    "singular-field",
    "a private field that every method assigns before reading could be a local variable",
)
.pmd("design", "SingularField")
.opt_in()
.options(&[OptionSpec {
    name: "ignored-annotations",
    default: OptionDefault::List(&[
        "java.lang.Deprecated",
        "javafx.fxml.FXML",
        "lombok.Getter",
        "lombok.Setter",
        "lombok.experimental.Delegate",
    ]),
    help: "annotations, by qualified name, of fields that should not be reported",
}]);

/// Annotations of a class for which Lombok writes methods that use all of
/// its fields.
const LOMBOK_USES: [&str; 6] = [
    "lombok.Builder",
    "lombok.Data",
    "lombok.EqualsAndHashCode",
    "lombok.Getter",
    "lombok.Setter",
    "lombok.Value",
];

/// Whether an annotation of `node` is one of `listed`, by qualified name.
fn has_annotation(node: &SyntaxNode, listed: &[impl AsRef<str>], root: &SyntaxNode) -> bool {
    ast::annotations(node).iter().any(|annotation| {
        let written = ast::annotation_name(annotation);
        // The name may start with that of a class around it.
        let (head, rest) = written.split_at(written.find('.').unwrap_or(written.len()));
        listed.iter().any(|name| {
            let name = name.as_ref();
            written == name
                || name
                    .strip_suffix(rest)
                    .is_some_and(|name| classes::refers_to(root, head, name))
        })
    })
}

/// Whether only the code of this file can use a field: it is private, or
/// the class it is in is, or that is a local or anonymous class.
fn is_hidden(declaration: &SyntaxNode) -> bool {
    declaration.ancestors().any(|around| {
        ast::has_modifier(&around, PRIVATE_KW)
            || matches!(around.kind(), BLOCK | NEW_EXPR | ENUM_CONSTANT)
    })
}

/// The changeable fields that only this file can use, each with its
/// declaration and the class it is in.
fn hidden_fields<'a>(
    ctx: &Context<'a>,
) -> impl Iterator<Item = (&'a Variable, SyntaxNode, SyntaxNode)> {
    ctx.flow().variables.iter().filter_map(|variable| {
        if variable.kind != Kind::Field {
            return None;
        }
        let declaration = variable.node.parent()?;
        if ast::has_modifier(&declaration, FINAL_KW) || !is_hidden(&declaration) {
            return None;
        }
        let owner = ast::owner(&declaration)?;
        (!ast::is_interface(&owner)).then_some((variable, declaration, owner))
    })
}

impl Rule for SingularField {
    fn meta(&self) -> &'static RuleMeta {
        &SINGULAR_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let ignored = ctx.options.list("ignored-annotations");
        for (field, declaration, owner) in hidden_fields(ctx) {
            if !field.is_read
                || field.is_captured
                || field.is_read_first
                || has_annotation(&declaration, ignored, ctx.root)
                || has_annotation(&owner, &LOMBOK_USES, ctx.root)
                || unused::is_marked_unused(&declaration)
                || ctx.flow().outside_use(field, &owner).0
            {
                continue;
            }
            let Some(name) = ast::name(&field.node) else {
                continue;
            };
            out.push(Diagnostic::new(
                &SINGULAR_META,
                name.text_range(),
                format!(
                    "`{}` is always assigned before it is read; it could be a local variable",
                    name.text()
                ),
            ));
        }
    }
}

// --- Fields that could be final -----------------------------------------------

/// `final` tells the reader that a field keeps the value the constructor
/// gave it, and makes it safe to share the object between threads.
pub(crate) struct ImmutableField;

static IMMUTABLE_META: RuleMeta = RuleMeta::new(
    "immutable-field",
    "a private field that never changes once the object is constructed should be final",
)
.pmd("design", "ImmutableField")
.opt_in();

/// Annotations of a class for which Lombok writes code that assigns its
/// fields, or makes them final.
const LOMBOK_ASSIGNS: [&str; 4] = [
    "lombok.Builder",
    "lombok.Data",
    "lombok.Setter",
    "lombok.Value",
];

/// Annotations of fields that a tool gives a value.
const ASSIGNED_ELSEWHERE: [&str; 3] = [
    "lombok.Setter",
    "picocli.CommandLine.Option",
    "picocli.CommandLine.Parameters",
];

impl Rule for ImmutableField {
    fn meta(&self) -> &'static RuleMeta {
        &IMMUTABLE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (field, declaration, owner) in hidden_fields(ctx) {
            let has_one_value = match field.is_assigned {
                Assigned::Always => !field.is_assigned_twice,
                Assigned::Sometimes => false,
                Assigned::Never => flow::initializer(&field.node).is_some(),
            };
            if !has_one_value
                || field.is_written_later
                || ast::has_modifier(&declaration, STATIC_KW)
                || ast::has_modifier(&declaration, VOLATILE_KW)
                || has_annotation(&declaration, &ASSIGNED_ELSEWHERE, ctx.root)
                || has_annotation(&owner, &LOMBOK_ASSIGNS, ctx.root)
                || ctx.flow().outside_use(field, &owner).1
            {
                continue;
            }
            let Some(name) = ast::name(&field.node) else {
                continue;
            };
            out.push(Diagnostic::new(
                &IMMUTABLE_META,
                name.text_range(),
                format!("`{}` never changes, so it can be final", name.text()),
            ));
        }
    }
}
