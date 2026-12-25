use std::collections::HashSet;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, SyntaxToken, TextSize, prev_significant_token};

use super::this_usage::this_of;
use super::visibility_modifier::is_listed;
use crate::frames::{self, Frames};
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, scope};

/// A private field that its file never names after declaring it. One that is
/// only written to counts as used, unlike for `unused-private-field`.
pub(crate) struct UnusedPrivateFieldCheckstyle;

static META: RuleMeta = RuleMeta::new(
    "unused-private-field-checkstyle",
    "private fields should be read or written somewhere",
)
.checkstyle("UnusedPrivateField")
.opt_in()
.options(&[
    OptionSpec {
        name: "ignore-annotation-canonical-names",
        default: OptionDefault::List(&["java.io.Serial"]),
        help: "annotations, by qualified name, of fields that are used some other way",
    },
    OptionSpec {
        name: "ignored-field-pattern",
        default: OptionDefault::Regex("^serialVersionUID$"),
        help: "fields with a matching name are not reported",
    },
]);

/// Whether an identifier is the name that `node` declares.
fn is_declared_name(node: &SyntaxNode, token: &SyntaxToken) -> bool {
    let declares = node.kind().is_type_decl()
        || matches!(
            node.kind(),
            METHOD_DECL
                | CONSTRUCTOR_DECL
                | VARIABLE_DECLARATOR
                | PARAM
                | RESOURCE
                | ENUM_CONSTANT
                | TYPE_PATTERN
        );
    declares && ast::name(node).as_ref() == Some(token)
}

/// The fields a file names, as far as it shows whose they are.
#[derive(Default)]
struct Uses {
    /// Those named alone or after `this.`, with the start of the body of
    /// their type.
    own: HashSet<(TextSize, String)>,
    /// Those of a variable, with the simple name of its type.
    of_variables: HashSet<(String, String)>,
    /// Those of anything else, which can be in any type.
    of_unknown: HashSet<String>,
}

impl Uses {
    fn note(&mut self, node: &SyntaxNode, token: &SyntaxToken, frames: &Frames) {
        let name = token.text().to_string();
        let own = |name: String| {
            let ty = frames.type_with_private_field(&name)?;
            Some((ty.start, name))
        };
        match prev_significant_token(token).map(|before| before.kind()) {
            // Of a method reference, the name is of a method.
            Some(COLON_COLON) => {}
            Some(DOT) if this_of(node).is_some() => self.own.extend(own(name)),
            Some(DOT) => match type_of_receiver(node, frames) {
                Some(ty) => {
                    self.of_variables.insert((ty, name));
                }
                None => {
                    self.of_unknown.insert(name);
                }
            },
            _ if frames.variable(&name).is_none() => self.own.extend(own(name)),
            _ => {}
        }
    }

    fn has(&self, ty: &SyntaxNode, body: &SyntaxNode, name: &str) -> bool {
        self.of_unknown.contains(name)
            || self
                .own
                .contains(&(body.text_range().start(), name.to_string()))
            || self
                .of_variables
                .contains(&(ast::name_text(ty), name.to_string()))
    }
}

/// The simple name of the type of the local variable that `node`, the use of
/// a member, is made on.
fn type_of_receiver(node: &SyntaxNode, frames: &Frames) -> Option<String> {
    let receiver = ast::receiver(node).filter(|receiver| receiver.kind() == NAME_EXPR)?;
    let name = ast::name(&receiver)?;
    frames.variable(name.text())?;
    let ty = scope::resolve(&receiver, name.text())?.ty?;
    let written = ast::compact(&ty);
    let plain = written.split(['<', '[', '.']).next().unwrap_or_default();
    let is_plain = plain.len() == written.len() || !written.contains('.');
    (is_plain && plain != "var").then(|| plain.to_string())
}

impl Rule for UnusedPrivateFieldCheckstyle {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let private: Vec<_> = ctx
            .root
            .descendants()
            .filter(|node| node.kind() == FIELD_DECL && ast::has_modifier(node, PRIVATE_KW))
            .collect();
        let declared: HashSet<_> = private
            .iter()
            .flat_map(|declaration| declaration.children())
            .filter(|child| child.kind() == VARIABLE_DECLARATOR)
            .map(|variable| ast::name_text(&variable))
            .collect();
        let mut uses = Uses::default();
        frames::walk(ctx.root, |node, frames| {
            for token in ast::tokens(node) {
                if token.kind() == IDENT
                    && declared.contains(token.text())
                    && !is_declared_name(node, &token)
                {
                    uses.note(node, &token, frames);
                }
            }
        });
        let ignored = ctx.options.list("ignore-annotation-canonical-names");
        for declaration in private {
            let Some((body, ty)) = declaration
                .parent()
                .and_then(|body| Some((body.clone(), body.parent()?)))
            else {
                continue;
            };
            let is_ignored = ast::annotations(&declaration)
                .iter()
                .any(|annotation| is_listed(&ast::annotation_name(annotation), ignored, ctx.root));
            if is_ignored {
                continue;
            }
            for name in declaration
                .children()
                .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                .filter_map(|variable| ast::name(&variable))
            {
                if ctx.options.matches("ignored-field-pattern", name.text())
                    || uses.has(&ty, &body, name.text())
                {
                    continue;
                }
                out.push(Diagnostic::new(
                    &META,
                    name.text_range(),
                    format!("the private field `{}` is not used", name.text()),
                ));
            }
        }
    }
}
