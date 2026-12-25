use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, first_token};

use crate::ast::{self, Scope};
use crate::javadoc::Javadoc;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta};

/// The Javadoc comment of a method or constructor should agree with its
/// signature: a `@param` tag for each parameter and type parameter and for
/// nothing else, and a `@return` tag that says something if, and only if,
/// a value is returned.
///
/// A method without a comment is left to `missing-javadoc-method`, and one
/// whose comment has `{@inheritDoc}` takes its tags from what it overrides.
pub(crate) struct JavadocMethod;

static META: RuleMeta = RuleMeta::new(
    "javadoc-method",
    "the Javadoc tags of a method should match its parameters and return type",
)
.checkstyle("JavadocMethod")
.opt_in()
.options(&[
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&[
            "method",
            "constructor",
            "annotation-field",
            "compact-constructor",
        ]),
        help: "what is checked: `method`, `constructor`, `annotation-field`, `compact-constructor`",
    },
    OptionSpec {
        name: "access-modifiers",
        default: OptionDefault::List(&["public", "protected", "package", "private"]),
        help: "which methods are checked, by how they and the types around them are declared",
    },
    OptionSpec {
        name: "allowed-annotations",
        default: OptionDefault::List(&["Override"]),
        help: "annotations whose methods are not checked",
    },
    OptionSpec {
        name: "allow-missing-param-tags",
        default: OptionDefault::Bool(false),
        help: "whether a parameter may go without a `@param` tag",
    },
    OptionSpec {
        name: "allow-missing-return-tag",
        default: OptionDefault::Bool(false),
        help: "whether a method that returns a value may go without a `@return` tag",
    },
    OptionSpec {
        name: "allow-inline-return",
        default: OptionDefault::Bool(false),
        help: "whether `{@return ...}` in the description counts as the `@return` tag",
    },
    OptionSpec {
        name: "validate-throws",
        default: OptionDefault::Bool(false),
        help: "whether each exception the method declares or throws needs a `@throws` tag",
    },
]);

/// Whether the comment has `{@inheritDoc}`, with or without spaces before
/// the closing brace.
pub(crate) fn inherits_doc(text: &str) -> bool {
    let mut rest = text;
    while let Some(open) = rest.find("{@inheritDoc") {
        rest = &rest[open + "{@inheritDoc".len()..];
        if rest.trim_start().starts_with('}') {
            return true;
        }
    }
    false
}

/// Whether `list` of access modifiers has the one `scope` is written with.
/// How visible the type a method is in is, as Checkstyle has it: the
/// nearest class, interface, enum or annotation type around it counts,
/// whatever is around that. A record is not one of these, so a method with
/// only records around it has no such type, and neither has one in an
/// anonymous class: those are not checked.
fn scope_around(node: &SyntaxNode) -> Option<Scope> {
    for ancestor in node.ancestors().skip(1) {
        match ancestor.kind() {
            RECORD_DECL => {}
            kind if kind.is_type_decl() => return Some(ast::declared_scope(&ancestor)),
            NEW_EXPR if child_node(&ancestor, CLASS_BODY).is_some() => return None,
            _ => {}
        }
    }
    None
}

fn lists(list: &[String], scope: Scope) -> bool {
    list.iter().any(|item| item.trim() == scope.name())
}

/// Something a `@param` tag is expected for: how the tag names it, and
/// where a missing tag is reported.
struct Expected {
    name: String,
    at: TextRange,
    documented: bool,
}

fn expected_params(node: &SyntaxNode) -> Vec<Expected> {
    let mut expected = Vec::new();
    if let Some(type_params) = child_node(node, TYPE_PARAMS) {
        for param in type_params
            .children()
            .filter(|child| child.kind() == TYPE_PARAM)
        {
            if let Some(name) = ast::name(&param) {
                expected.push(Expected {
                    name: format!("<{}>", name.text()),
                    at: name.text_range(),
                    documented: false,
                });
            }
        }
    }
    let compact = node.kind() == CONSTRUCTOR_DECL && child_node(node, PARAM_LIST).is_none();
    if compact {
        // A compact constructor has its record's components as parameters,
        // and is where one that lacks a tag is reported.
        let at = first_token(node).map(|token| token.text_range());
        let components = ast::owner(node)
            .map(|record| ast::params(&record))
            .unwrap_or_default();
        for component in components {
            if let (Some(name), Some(at)) = (ast::name(&component), at) {
                expected.push(Expected {
                    name: name.text().to_string(),
                    at,
                    documented: false,
                });
            }
        }
    } else {
        // A receiver parameter (`T this`) has no name and needs no tag.
        for param in ast::params(node) {
            if let Some(name) = ast::name(&param) {
                expected.push(Expected {
                    name: name.text().to_string(),
                    at: name.text_range(),
                    documented: false,
                });
            }
        }
    }
    expected
}

/// The last name of a dotted type name, without type arguments.
fn simple_name(name: &str) -> &str {
    let name = name.split('<').next().unwrap_or(name);
    name.rsplit('.').next().unwrap_or(name)
}

/// The exceptions a method must document when `validate-throws` is on:
/// those of its `throws` clause, and those it creates and throws itself
/// outside any `try`, lambda or nested class. Each with the range of its
/// name.
fn thrown(node: &SyntaxNode) -> Vec<(String, TextRange)> {
    let mut found = Vec::new();
    if let Some(clause) = child_node(node, THROWS_CLAUSE) {
        for ty in clause.children() {
            found.push((ast::compact(&ty), ty.text_range()));
        }
    }
    let Some(body) = ast::body(node) else {
        return found;
    };
    for statement in body
        .descendants()
        .filter(|inner| inner.kind() == THROW_STMT)
    {
        let nested = statement
            .ancestors()
            .take_while(|ancestor| ancestor != &body)
            .any(|ancestor| matches!(ancestor.kind(), TRY_STMT | LAMBDA_EXPR | CLASS_BODY));
        if nested {
            continue;
        }
        let Some(created) = statement
            .children()
            .next()
            .filter(|expr| expr.kind() == NEW_EXPR)
        else {
            continue;
        };
        if let Some(ty) = created.children().find(|child| ast::is_type(child.kind())) {
            let name = ast::compact(&ty);
            if !found.iter().any(|(known, _)| known == &name) {
                found.push((name, ty.text_range()));
            }
        }
    }
    found
}

impl Rule for JavadocMethod {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !ast::in_tokens(ctx.options.list("tokens"), node) {
            return;
        }
        let Some(comment) = ast::javadoc(node) else {
            return;
        };
        let access = ctx.options.list("access-modifiers");
        if !lists(access, ast::declared_scope(node))
            || !scope_around(node).is_some_and(|around| lists(access, around))
            // The elements of an annotation type are checked whatever
            // they are annotated with.
            || (ast::declaration_kind(node) != Some("annotation-field")
                && ast::has_annotation_written(node, ctx.options.list("allowed-annotations")))
        {
            return;
        }
        let Some(first) = first_token(node) else {
            return;
        };
        if inherits_doc(comment.text()) {
            // Its tags are those of what it overrides. A static or private
            // method overrides nothing.
            if ast::has_modifier(node, STATIC_KW) || ast::has_modifier(node, PRIVATE_KW) {
                out.push(Diagnostic::new(
                    &META,
                    first.text_range(),
                    "`{@inheritDoc}` on a method that cannot override anything",
                ));
            }
            return;
        }
        let doc = Javadoc::of(&comment);
        if doc.malformed {
            return;
        }

        // Parameters and type parameters.
        let mut expected = expected_params(node);
        for tag in doc.tags_named("param") {
            let (argument, _) = doc.tag_argument(tag);
            // The name ends where what can be in one does: `@param key:`
            // is about `key`.
            let end = argument
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '<' | '>')))
                .unwrap_or(argument.len());
            let argument = &argument[..end];
            if argument.is_empty() {
                continue;
            }
            match expected.iter_mut().find(|param| param.name == argument) {
                Some(param) if !param.documented => param.documented = true,
                Some(_) => out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    format!("`{argument}` already has a `@param` tag"),
                )),
                None => out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    format!("`@param {argument}` names no parameter of the method"),
                )),
            }
        }
        if !ctx.options.bool("allow-missing-param-tags") {
            for param in expected.iter().filter(|param| !param.documented) {
                out.push(Diagnostic::new(
                    &META,
                    param.at,
                    format!("`{}` has no `@param` tag", param.name),
                ));
            }
        }

        // The returned value. A `@return` tag that says nothing is as good
        // as none.
        let returns_value = node.kind() == METHOD_DECL
            && ast::declared_type(node).is_some_and(|ty| ast::compact(&ty) != "void");
        let mut described = doc
            .tags_named("return")
            .filter(|tag| !doc.tag_body(tag).trim().is_empty());
        let has_return = described.next().is_some();
        if returns_value {
            for tag in described {
                out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    "the method already has a `@return` tag",
                ));
            }
            let inline = ctx.options.bool("allow-inline-return") && doc.has_inline_tag("return");
            if !has_return && !inline && !ctx.options.bool("allow-missing-return-tag") {
                out.push(Diagnostic::new(
                    &META,
                    first.text_range(),
                    "the method returns a value and has no `@return` tag that describes it",
                ));
            }
        } else {
            for tag in doc
                .tags_named("return")
                .filter(|tag| !doc.tag_body(tag).trim().is_empty())
            {
                out.push(Diagnostic::new(
                    &META,
                    doc.tag_range(tag),
                    "`@return` tag on something that returns no value",
                ));
            }
        }

        if ctx.options.bool("validate-throws") {
            let documented: Vec<String> = doc
                .tags
                .iter()
                .filter(|tag| matches!(tag.name, "throws" | "exception"))
                .map(|tag| {
                    // The name ends where what can be in one does.
                    let (name, _) = doc.tag_argument(tag);
                    let end = name
                        .find(|c: char| {
                            !(c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))
                        })
                        .unwrap_or(name.len());
                    name[..end].to_string()
                })
                .collect();
            for (name, at) in thrown(node) {
                let known = documented
                    .iter()
                    .any(|tag| simple_name(tag) == simple_name(&name));
                if !known {
                    out.push(Diagnostic::new(
                        &META,
                        at,
                        format!("`{name}` has no `@throws` tag"),
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherit_doc() {
        assert!(inherits_doc("/** {@inheritDoc} */"));
        assert!(inherits_doc("/** Text {@inheritDoc } more. */"));
        assert!(!inherits_doc("/** Text { @inheritDoc} more. */"));
        assert!(!inherits_doc("/** {@inheritdoc} */"));
        assert!(!inherits_doc("/** @inheritDoc */"));
        assert!(!inherits_doc("/** {@inheritDoc x} */"));
    }
}
