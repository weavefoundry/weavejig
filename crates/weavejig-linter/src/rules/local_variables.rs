//! How the local variables of a method are declared, as PMD has it.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, child_token};

use super::annotation_style::choice;
use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types, is_var};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// A `var` where a type could be written out.
pub(crate) struct UseExplicitTypes;

const ALLOW_LITERALS: &str = "allow-literals";
const ALLOW_CTORS: &str = "allow-ctors";
const ALLOW_CASTS: &str = "allow-casts";
const ALLOW_LOOP_VARIABLE: &str = "allow-loop-variable";
const ALLOW_LONG_NAMES: &str = "allow-long-type-names";

static EXPLICIT_META: RuleMeta = RuleMeta::new(
    "use-explicit-types",
    "a local variable should have its type written out rather than `var`",
)
.pmd("codestyle", "UseExplicitTypes")
.opt_in()
.options(&[
    OptionSpec {
        name: ALLOW_LITERALS,
        default: OptionDefault::Bool(false),
        help: "allow `var` for a variable that is given a literal: `var name = \"x\";`",
    },
    OptionSpec {
        name: ALLOW_CTORS,
        default: OptionDefault::Bool(false),
        help: "allow `var` for a variable that is given a new object: `var names = new Names();`",
    },
    OptionSpec {
        name: ALLOW_CASTS,
        default: OptionDefault::Bool(false),
        help: "allow `var` for a variable that is given a cast: `var name = (String) value;`",
    },
    OptionSpec {
        name: ALLOW_LOOP_VARIABLE,
        default: OptionDefault::Bool(false),
        help: "allow `var` for the variable of a `for (var name : names)`",
    },
    OptionSpec {
        name: ALLOW_LONG_NAMES,
        default: OptionDefault::Int(0),
        help: "allow `var` for a type whose name, type arguments included, has at least this many characters; 0 for none",
    },
]);

/// A type as code would name it: without packages.
fn simple_name(ty: &Type) -> String {
    let full = ty.to_string();
    let is_separator = |c: char| !c.is_alphanumeric() && !matches!(c, '_' | '$');
    full.split_inclusive(is_separator)
        .filter(|part| !(part.ends_with('.') && part.starts_with(char::is_lowercase)))
        .collect()
}

/// Whether a value is a literal, with a sign or parentheses or without.
fn is_literal_value(value: &SyntaxNode) -> bool {
    let value = ast::unparenthesized(value);
    value.kind() == LITERAL
        || value.kind() == PREFIX_EXPR
            && value
                .children()
                .next()
                .is_some_and(|operand| operand.kind() == LITERAL)
}

impl Rule for UseExplicitTypes {
    fn meta(&self) -> &'static RuleMeta {
        &EXPLICIT_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[LOCAL_VAR_DECL, RESOURCE]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_var(node) {
            return;
        }
        // `var` declares one variable at a time.
        let variable = match node.kind() {
            RESOURCE => Some(node.clone()),
            _ => child_node(node, VARIABLE_DECLARATOR),
        };
        let Some(variable) = variable else {
            return;
        };
        let is_loop_variable = node
            .parent()
            .is_some_and(|parent| parent.kind() == FOREACH_STMT);
        if is_loop_variable {
            if ctx.options.bool(ALLOW_LOOP_VARIABLE) {
                return;
            }
        } else if let Some(value) = variable.children().last() {
            let is_allowed = match ast::unparenthesized(&value).kind() {
                NEW_EXPR => ctx.options.bool(ALLOW_CTORS),
                CAST_EXPR => ctx.options.bool(ALLOW_CASTS),
                _ => ctx.options.bool(ALLOW_LITERALS) && is_literal_value(&value),
            };
            if is_allowed {
                return;
            }
        }
        let long = ctx.options.int(ALLOW_LONG_NAMES);
        if long > 0 {
            let ty = ctx.types().variable_type(&variable);
            if ty.is_known() && simple_name(&ty).chars().count() as i64 >= long {
                return;
            }
        }
        if let Some(name) = ast::name(&variable) {
            out.push(Diagnostic::new(
                &EXPLICIT_META,
                name.text_range(),
                format!("the type of `{}` should be written out", name.text()),
            ));
        }
    }
}

/// The variables of a block declared all together at its start, and given
/// their values later, as C once had it.
pub(crate) struct LocalVariableDeclarationShouldBeAtStartOfBlock;

const SORT_BY: &str = "sort-by";
const CASE_SENSITIVE: &str = "case-sensitive-sorting";
const BEFORE_THIS_SUPER: &str = "require-before-this-super";

static START_META: RuleMeta = RuleMeta::new(
    "local-variable-declaration-should-be-at-start-of-block",
    "local variables should be declared at the start of their block, without a value",
)
.pmd(
    "codestyle",
    "LocalVariableDeclarationShouldBeAtStartOfBlock",
)
.opt_in()
.options(&[
    OptionSpec {
        name: SORT_BY,
        default: OptionDefault::Str("none"),
        help: "the order of the declarations: `none`, `name`, or `type` and then name",
    },
    OptionSpec {
        name: CASE_SENSITIVE,
        default: OptionDefault::Bool(false),
        help: "sort capital letters before small ones",
    },
    OptionSpec {
        name: BEFORE_THIS_SUPER,
        default: OptionDefault::Bool(true),
        help: "declare them before `this(…)` and `super(…)`, as Java 25 allows, rather than after",
    },
]);

/// Whether a statement is `this(…);` or `super(…);`.
fn is_constructor_call(statement: &SyntaxNode) -> bool {
    statement.kind() == EXPR_STMT
        && child_node(statement, METHOD_CALL).is_some_and(|call| {
            // `super.show()` has a name, `super(…)` has none.
            ast::call(&call).is_none()
                && call
                    .children()
                    .any(|child| matches!(child.kind(), THIS_EXPR | SUPER_EXPR))
        })
}

/// What a declaration is sorted by: its type, if that counts, and its first
/// name.
fn sort_key(declaration: &SyntaxNode, by_type: bool, exact: bool, types: &Types) -> [String; 2] {
    let name = child_node(declaration, VARIABLE_DECLARATOR)
        .map_or_else(String::new, |first| ast::name_text(&first));
    let written = ast::declared_type(declaration).filter(|_| by_type);
    // An array goes by what it is of.
    let ty = written.map_or_else(String::new, |written| {
        let mut element = types.written(&written);
        while let Type::Array(inner) = element {
            element = *inner;
        }
        match &element {
            Type::Class(name, _) => name.rsplit('.').next().unwrap_or(name).to_string(),
            Type::Unknown => ast::compact(&written),
            other => other.to_string(),
        }
    });
    [ty, name].map(|text| if exact { text } else { text.to_lowercase() })
}

impl Rule for LocalVariableDeclarationShouldBeAtStartOfBlock {
    fn meta(&self) -> &'static RuleMeta {
        &START_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[BLOCK, SWITCH_GROUP]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let statements: Vec<SyntaxNode> = node
            .children()
            .filter(|child| child.kind() != CASE_LABEL)
            .collect();
        let sort_by = choice(ctx, SORT_BY);
        // The `this(…)` or `super(…)` that the declarations come after.
        let call = if ctx.options.bool(BEFORE_THIS_SUPER) {
            None
        } else {
            statements.iter().position(is_constructor_call)
        };
        let mut is_start = true;
        let mut previous: Option<(String, [String; 2])> = None;
        for (index, statement) in statements.iter().enumerate() {
            if statement.kind() != LOCAL_VAR_DECL {
                is_start &= call == Some(index);
                continue;
            }
            // A `var` cannot do without its value.
            if is_var(statement) {
                continue;
            }
            let variables: Vec<SyntaxNode> = statement
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .collect();
            let Some(first) = variables.first().and_then(ast::name) else {
                continue;
            };
            if !is_start || call.is_some_and(|call| index < call) {
                out.push(Diagnostic::new(
                    &START_META,
                    first.text_range(),
                    format!("declare `{}` at the start of the block", first.text()),
                ));
            }
            for variable in &variables {
                if child_token(variable, EQ).is_some()
                    && let Some(name) = ast::name(variable)
                {
                    out.push(Diagnostic::new(
                        &START_META,
                        name.text_range(),
                        format!("declare `{}` without giving it a value yet", name.text()),
                    ));
                }
            }
            if !is_start || sort_by == "none" {
                continue;
            }
            let exact = ctx.options.bool(CASE_SENSITIVE);
            let key = sort_key(statement, sort_by == "type", exact, ctx.types());
            if let Some((other, _)) = previous.as_ref().filter(|(_, other)| key < *other) {
                out.push(Diagnostic::new(
                    &START_META,
                    first.text_range(),
                    format!("by {sort_by}, `{}` comes before `{other}`", first.text()),
                ));
            }
            previous = Some((first.text().to_string(), key));
        }
    }
}
