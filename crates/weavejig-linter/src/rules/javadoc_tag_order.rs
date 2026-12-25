//! Rules about the order of Javadoc block tags of one kind: `@param` as
//! the parameters are declared, `@throws` by name, and `@see` from near to
//! far.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node};

use crate::javadoc::{BlockTag, Javadoc};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// Whether a tag names something thrown.
pub(super) fn is_throws(tag: &BlockTag<'_>) -> bool {
    matches!(tag.name, "throws" | "exception")
}

/// The name that starts the text of a tag: letters, digits, `_`, `$` and
/// what else `extra` allows.
pub(super) fn leading_name(doc: &Javadoc<'_>, tag: &BlockTag<'_>, extra: &[char]) -> String {
    doc.tag_body(tag)
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '$') || extra.contains(c))
        .collect()
}

// --- Parameters --------------------------------------------------------------

/// `@param` tags are easiest to compare with a declaration if they come in
/// its order: its type parameters, then its parameters or components.
pub(crate) struct JavadocParamOrder;

static PARAM_META: RuleMeta = RuleMeta::new(
    "javadoc-param-order",
    "`@param` tags should be in the order of the parameters",
)
.checkstyle("JavadocParamOrder")
.opt_in();

/// What `@param` tags can be about, in the order it is declared. A type
/// parameter is written as in the tag, `<T>`.
fn parameters(target: &SyntaxNode) -> Vec<String> {
    let type_parameters = child_node(target, TYPE_PARAMS)
        .into_iter()
        .flat_map(|list| list.children())
        .filter(|child| child.kind() == TYPE_PARAM)
        .map(|parameter| format!("<{}>", ast::name_text(&parameter)));
    let is_compact = target.kind() == CONSTRUCTOR_DECL && child_node(target, PARAM_LIST).is_none();
    let declares_them = if is_compact {
        ast::owner(target)
    } else {
        Some(target.clone())
    };
    let parameters = declares_them
        .iter()
        .flat_map(ast::params)
        .map(|parameter| ast::name_text(&parameter));
    type_parameters.chain(parameters).collect()
}

impl Rule for JavadocParamOrder {
    fn meta(&self) -> &'static RuleMeta {
        &PARAM_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, target) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed || doc.tags.iter().filter(|tag| tag.name == "param").count() < 2 {
                continue;
            }
            let parameters = parameters(target);
            let mut latest = 0;
            for tag in doc.tags.iter().filter(|tag| tag.name == "param") {
                let mut name = leading_name(&doc, tag, &['<', '>']);
                if name.starts_with('<') {
                    name.truncate(name.find('>').map_or(name.len(), |end| end + 1));
                }
                let Some(index) = parameters.iter().position(|known| *known == name) else {
                    continue;
                };
                if index < latest {
                    out.push(Diagnostic::new(
                        &PARAM_META,
                        doc.tag_range(tag),
                        format!(
                            "`@param {name}` should come before `@param {}`, as in the declaration",
                            parameters[latest]
                        ),
                    ));
                }
                latest = latest.max(index);
            }
        }
    }
}

// --- Exceptions ----------------------------------------------------------------

/// The exceptions a method documents, in the order of their names as
/// written.
pub(crate) struct JavadocThrowsOrder;

static THROWS_META: RuleMeta = RuleMeta::new(
    "javadoc-throws-order",
    "`@throws` tags should be in alphabetical order",
)
.checkstyle("JavadocThrowsOrder")
.opt_in();

impl Rule for JavadocThrowsOrder {
    fn meta(&self) -> &'static RuleMeta {
        &THROWS_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, _) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed {
                continue;
            }
            let mut latest = String::new();
            for tag in doc.tags.iter().filter(|tag| is_throws(tag)) {
                let name = leading_name(&doc, tag, &['.']);
                if name < latest {
                    out.push(Diagnostic::new(
                        &THROWS_META,
                        doc.tag_range(tag),
                        format!("`@{} {name}` should come before `{latest}`", tag.name),
                    ));
                } else {
                    latest = name;
                }
            }
        }
    }
}

// --- References ------------------------------------------------------------------

/// `@see` tags lead from what is near to what is far: members of the class
/// itself, classes of the package and their members, classes of other
/// packages and theirs, and packages. Among the members of a class, fields
/// come before constructors and those before methods. What has the same
/// name is kept together, the fewest parameters first.
///
/// Links and book titles may be anywhere.
pub(crate) struct JavadocSeeTagOrder;

static SEE_META: RuleMeta = RuleMeta::new(
    "javadoc-see-tag-order",
    "`@see` tags should go from near to far",
)
.checkstyle("JavadocSeeTagOrder")
.opt_in();

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Distance {
    /// `#name`
    Here,
    /// `Class`
    Near,
    /// `package.Class`
    Far,
    /// `package`
    Package,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Part {
    Whole,
    Field,
    Constructor,
    Method,
}

/// What a `@see` tag refers to.
#[derive(Debug, Clone)]
struct Reference {
    distance: Distance,
    part: Part,
    /// The class of a member as written.
    owner: String,
    name: String,
    parameters: Option<usize>,
    written: String,
}

/// How many parameters a list of them has, going by its commas alone as
/// Checkstyle does: `Map<K, V>` is two.
fn count_parameters(list: &str) -> usize {
    if list.trim().is_empty() {
        return 0;
    }
    list.split(',').count()
}

/// Splits what a Java name could be off the start of `text`.
fn split_name(text: &str) -> (&str, &str) {
    let end = text
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$' | '.')))
        .unwrap_or(text.len());
    text.split_at(end)
}

impl Reference {
    /// Reads the text of a `@see` tag; `None` for what is no reference, or
    /// cannot be told from its form. `enclosing` is the class the comment
    /// is in.
    fn read(text: &str, enclosing: &str) -> Option<Reference> {
        let text = text.trim_start();
        let (owner, mut rest) = split_name(text);
        if rest.starts_with('<') && !owner.is_empty() {
            rest = &rest[rest.find('>')? + 1..];
        }
        let ends = |rest: &str| rest.is_empty() || rest.starts_with(char::is_whitespace);
        let (owner_name, is_qualified) = match owner.rsplit_once('.') {
            Some((_, name)) => (name, true),
            None => (owner, false),
        };
        let distance = match (owner.is_empty(), is_qualified) {
            (true, _) => Distance::Here,
            (false, false) => Distance::Near,
            (false, true) => Distance::Far,
        };
        let Some(member) = rest.strip_prefix('#') else {
            if !ends(rest) || owner.is_empty() {
                return None;
            }
            let is_class = owner_name.starts_with(char::is_uppercase);
            let is_package = is_qualified && !owner.contains(char::is_uppercase);
            if !is_class && !is_package || owner.split('.').any(str::is_empty) {
                return None;
            }
            return Some(Reference {
                distance: if is_class {
                    distance
                } else {
                    Distance::Package
                },
                part: Part::Whole,
                owner: String::new(),
                name: if is_class { owner_name } else { owner }.to_string(),
                parameters: None,
                written: owner.to_string(),
            });
        };
        let (name, rest) = split_name(member);
        if name.is_empty() {
            return None;
        }
        let parameters = match rest.strip_prefix('(') {
            Some(list) => Some(&list[..list.find(')')?]),
            None if ends(rest) => None,
            None => return None,
        };
        let class = if owner.is_empty() {
            enclosing
        } else {
            owner_name
        };
        let part = match parameters {
            None => Part::Field,
            Some(_) if name == class => Part::Constructor,
            Some(_) => Part::Method,
        };
        Some(Reference {
            distance,
            part,
            owner: owner.to_string(),
            name: name.to_string(),
            parameters: parameters.map(count_parameters),
            written: match parameters {
                Some(list) => format!("{owner}#{name}({list})"),
                None => format!("{owner}#{name}"),
            },
        })
    }

    fn rank(&self) -> (Distance, Part) {
        (self.distance, self.part)
    }

    /// What is kept together: the overloads of a method, and classes of the
    /// same simple name.
    fn group(&self) -> (Distance, Part, String, String) {
        (
            self.distance,
            self.part,
            self.owner.clone(),
            self.name.clone(),
        )
    }

    /// Whether this one, right before `next`, does not keep it from others
    /// of its group. Only members of one kind are compared.
    fn goes_with(&self, next: &Reference) -> bool {
        self.part != next.part
            || self.name == next.name
                && (self.part != Part::Constructor || self.owner == next.owner)
    }
}

impl Rule for JavadocSeeTagOrder {
    fn meta(&self) -> &'static RuleMeta {
        &SEE_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        for (comment, target) in ctx.documenting() {
            let doc = ctx.javadoc(comment);
            if doc.malformed || doc.tags.iter().filter(|tag| tag.name == "see").count() < 2 {
                continue;
            }
            let enclosing = if target.kind().is_type_decl() {
                ast::name_text(target)
            } else {
                ast::enclosing_type(target).map_or(String::new(), |ty| ast::name_text(&ty))
            };
            let mut farthest: Option<Reference> = None;
            let mut previous: Option<Reference> = None;
            // The last of every group.
            let mut groups: HashMap<_, Reference> = HashMap::new();
            for tag in doc.tags.iter().filter(|tag| tag.name == "see") {
                let Some(this) = Reference::read(&doc.tag_body(tag), &enclosing) else {
                    continue;
                };
                let alike = groups.get(&this.group());
                let belongs_before = farthest
                    .as_ref()
                    .filter(|other| other.rank() > this.rank())
                    .or(alike.filter(|other| other.parameters > this.parameters))
                    .or(previous
                        .as_ref()
                        .filter(|other| alike.is_some() && !other.goes_with(&this)));
                if let Some(other) = belongs_before {
                    out.push(Diagnostic::new(
                        &SEE_META,
                        doc.tag_range(tag),
                        format!(
                            "`@see {}` should come before `@see {}`",
                            this.written, other.written
                        ),
                    ));
                }
                if farthest
                    .as_ref()
                    .is_none_or(|other| this.rank() >= other.rank())
                {
                    farthest = Some(this.clone());
                }
                groups.insert(this.group(), this.clone());
                previous = Some(this);
            }
        }
    }
}
