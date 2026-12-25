//! Which declarations have to have a Javadoc comment, and what no comment
//! should say, as PMD has it.

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize};

use super::annotation_style::choice;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// The declarations that need a Javadoc comment, one kind at a time.
///
/// `missing-javadoc-type`, `missing-javadoc-method` and `javadoc-variable`
/// ask for comments by how visible a declaration is.
pub(crate) struct CommentRequired;

const fn requirement(name: &'static str, default: &'static str, help: &'static str) -> OptionSpec {
    OptionSpec {
        name,
        default: OptionDefault::Str(default),
        help,
    }
}

static REQUIRED_META: RuleMeta = RuleMeta::new(
    "comment-required",
    "classes, fields and methods should have a Javadoc comment, or should not",
)
.pmd("documentation", "CommentRequired")
.opt_in()
.options(&[
    requirement(
        CLASSES,
        "required",
        "for classes and interfaces: `required`, `ignored` or `unwanted`",
    ),
    requirement(ENUMS, "required", "for enums"),
    requirement(FIELDS, "required", "for fields"),
    requirement(PUBLIC, "required", "for public methods and constructors"),
    requirement(
        PROTECTED,
        "required",
        "for protected methods and constructors",
    ),
    requirement(
        ACCESSORS,
        "ignored",
        "for the getters and setters of fields",
    ),
    requirement(
        OVERRIDES,
        "ignored",
        "for methods that override or implement another",
    ),
    requirement(SERIAL_VERSION, "ignored", "for `serialVersionUID`"),
    requirement(SERIAL_FIELDS, "ignored", "for `serialPersistentFields`"),
]);

const CLASSES: &str = "class-comment-requirement";
const ENUMS: &str = "enum-comment-requirement";
const FIELDS: &str = "field-comment-requirement";
const PUBLIC: &str = "public-method-comment-requirement";
const PROTECTED: &str = "protected-method-comment-requirement";
const ACCESSORS: &str = "accessor-comment-requirement";
const OVERRIDES: &str = "method-with-override-comment-requirement";
const SERIAL_VERSION: &str = "serial-version-uid-comment-required";
const SERIAL_FIELDS: &str = "serial-persistent-fields-comment-required";

/// Whether a declaration comes after a Javadoc comment, or after one in
/// Markdown.
fn is_documented(declaration: &SyntaxNode) -> bool {
    if ast::javadoc(declaration).is_some() {
        return true;
    }
    let mut previous = declaration.prev_sibling_or_token();
    while let Some(token) = previous.and_then(|element| element.into_token()) {
        match token.kind() {
            LINE_COMMENT if token.text().starts_with("///") => return true,
            WHITESPACE | BLOCK_COMMENT | LINE_COMMENT => previous = token.prev_sibling_or_token(),
            _ => return false,
        }
    }
    false
}

/// Whether a field is a constant of its own, as the serialization of Java
/// looks for them, called `name`.
fn is_serial(field: &SyntaxNode, name: &str, ty: &str) -> bool {
    let is_named = field
        .children()
        .any(|child| child.kind() == VARIABLE_DECLARATOR && ast::name_text(&child) == name);
    is_named
        && ast::has_modifier(field, STATIC_KW)
        && ast::has_modifier(field, FINAL_KW)
        && ast::declared_type(field).is_some_and(|written| {
            let text = ast::compact(field);
            match ty.strip_suffix("[]") {
                None => ast::compact(&written) == ty,
                Some(element) => ast::compact(&written).starts_with(element) && text.contains("[]"),
            }
        })
}

/// The names of the fields a class declares, or of a record's components.
fn field_names(class: &SyntaxNode) -> Vec<String> {
    let components = match class.kind() {
        RECORD_DECL => ast::params(class),
        _ => Vec::new(),
    };
    ast::members(class)
        .iter()
        .filter(|member| member.kind() == FIELD_DECL)
        .flat_map(SyntaxNode::children)
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        .chain(components)
        .map(|variable| ast::name_text(&variable))
        .collect()
}

/// Whether a method is the getter or setter of a field of its class, going
/// by their names: `getSize()`, `isEmpty()` and `setSize(…)`, or plainly
/// `size()`.
fn is_accessor(method: &SyntaxNode) -> bool {
    let is_void = ast::declared_type(method).is_none_or(|ty| ast::compact(&ty) == "void");
    let returned = ast::declared_type(method).map(|ty| ast::compact(&ty));
    let name = ast::name_text(method);
    let prefixes: &[&str] = match ast::params(method).len() {
        0 if returned.as_deref() == Some("boolean") => &["get", "is"],
        0 if !is_void => &["get"],
        1 if is_void => &["set"],
        _ => return false,
    };
    let Some(class) = ast::owner(method) else {
        return false;
    };
    let property = prefixes
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .filter(|rest| rest.starts_with(|first: char| !first.is_lowercase()));
    let property = property.unwrap_or(&name).to_lowercase();
    let fields = field_names(&class);
    (fields.iter()).any(|field| property == field.trim_start_matches('_').to_lowercase())
}

/// The name of a method or constructor, and the option about it.
fn method_requirement(ctx: &Context<'_>, method: &SyntaxNode) -> Option<&'static str> {
    if method.kind() == METHOD_DECL {
        if ast::has_annotation(method, "Override") || ctx.types().overrides(method) {
            return Some(OVERRIDES);
        }
        if is_accessor(method) {
            return Some(ACCESSORS);
        }
    }
    let is_private = ast::has_modifier(method, PRIVATE_KW);
    let is_in_interface = ast::owner(method).is_some_and(|owner| ast::is_interface(&owner));
    if ast::has_modifier(method, PUBLIC_KW) || is_in_interface && !is_private {
        Some(PUBLIC)
    } else if ast::has_modifier(method, PROTECTED_KW) {
        Some(PROTECTED)
    } else {
        None
    }
}

impl Rule for CommentRequired {
    fn meta(&self) -> &'static RuleMeta {
        &REQUIRED_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[
            CLASS_DECL,
            INTERFACE_DECL,
            ENUM_DECL,
            FIELD_DECL,
            METHOD_DECL,
            CONSTRUCTOR_DECL,
        ]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let (option, name) = match node.kind() {
            CLASS_DECL | INTERFACE_DECL => (Some(CLASSES), ast::name(node)),
            ENUM_DECL => (Some(ENUMS), ast::name(node)),
            FIELD_DECL => {
                let first = node
                    .children()
                    .find(|child| child.kind() == VARIABLE_DECLARATOR);
                let option = if is_serial(node, "serialVersionUID", "long") {
                    SERIAL_VERSION
                } else if is_serial(node, "serialPersistentFields", "ObjectStreamField[]") {
                    SERIAL_FIELDS
                } else {
                    FIELDS
                };
                (Some(option), first.and_then(|first| ast::name(&first)))
            }
            METHOD_DECL => (method_requirement(ctx, node), ast::name(node)),
            // The compact constructor of a record has the comment of that.
            CONSTRUCTOR_DECL if weavejig_syntax::child_node(node, PARAM_LIST).is_some() => {
                (method_requirement(ctx, node), ast::name(node))
            }
            _ => return,
        };
        let (Some(option), Some(name)) = (option, name) else {
            return;
        };
        let message = match (choice(ctx, option).as_str(), is_documented(node)) {
            ("required", false) => "needs a Javadoc comment",
            ("unwanted", true) => "should have no Javadoc comment",
            _ => return,
        };
        out.push(Diagnostic::new(
            &REQUIRED_META,
            name.text_range(),
            format!("`{}` {message}", name.text()),
        ));
    }
}

/// Words that comments are better off without.
pub(crate) struct CommentContent;

static CONTENT_META: RuleMeta = RuleMeta::new(
    "comment-content",
    "comments should not have words in them that a project does not want",
)
.pmd("documentation", "CommentContent")
.opt_in()
.options(&[OptionSpec {
    name: "forbidden-regex",
    default: OptionDefault::Regex("idiot|jerk"),
    help: "what no line of a comment should match",
}]);

/// Each line of a comment, without what makes it a comment, and where in
/// the comment it is.
fn comment_lines(comment: &SyntaxToken) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    comment.text().split('\n').map(move |line| {
        let start = at;
        at += line.len() + 1;
        let text = line.trim_start().trim_start_matches(['/', '*']);
        let text = text.trim_start();
        let start = start + (line.len() - text.len());
        (start, text.trim_end().trim_end_matches("*/").trim_end())
    })
}

impl Rule for CommentContent {
    fn meta(&self) -> &'static RuleMeta {
        &CONTENT_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(forbidden) = ctx.options.regex("forbidden-regex") else {
            return;
        };
        let comments = ctx
            .root
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind().is_comment());
        for comment in comments {
            for (start, line) in comment_lines(&comment) {
                if let Some(found) = forbidden.find(line) {
                    let at =
                        comment.text_range().start() + TextSize::new((start + found.start) as u32);
                    let words = &line[found];
                    out.push(Diagnostic::new(
                        &CONTENT_META,
                        TextRange::at(at, TextSize::of(words)),
                        format!("a comment should not say `{words}`"),
                    ));
                }
            }
        }
    }
}
