//! Classes that do not follow the JavaBeans conventions.

use std::collections::{HashMap, HashSet};

use weavejig_syntax::{SyntaxKind::*, SyntaxNode};

use crate::options::{OptionDefault, OptionSpec};
use crate::types::{Type, Types};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope};

/// Tools that work with JavaBeans need a constructor without parameters,
/// and a getter and a setter for each property. Which classes are beans
/// cannot be seen from the code, so the packages they are in have to be
/// configured.
pub(crate) struct InvalidJavaBean;

static META: RuleMeta = RuleMeta::new(
    "invalid-java-bean",
    "beans should have a getter and a setter for each property, and a constructor without parameters",
)
.pmd("design", "InvalidJavaBean")
.opt_in()
.options(&[
    OptionSpec {
        name: "packages",
        default: OptionDefault::List(&[]),
        help: "the packages whose classes are beans, each by its full name",
    },
    OptionSpec {
        name: "ensure-serialization",
        default: OptionDefault::Bool(false),
        help: "report beans that do not implement `java.io.Serializable`",
    },
]);

/// `Name` for a field called `name`.
fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Whether Lombok generates the accessors that `annotation` stands for.
fn is_generated(class: &SyntaxNode, field: &SyntaxNode, annotation: &str) -> bool {
    ast::has_annotation(class, "Data")
        || ast::has_annotation(class, annotation)
        || ast::has_annotation(field, annotation)
}

/// Whether a method returns something else than what a field holds, for
/// certain.
fn returns_other(types: &Types, method: &SyntaxNode, declarator: &SyntaxNode) -> bool {
    let (Some(returned), Some(declared)) = (
        ast::declared_type(method),
        declarator
            .parent()
            .and_then(|field| ast::declared_type(&field)),
    ) else {
        return false;
    };
    let known = (types.written(&returned), types.variable_type(declarator));
    if known.0.is_known() && known.1.is_known() {
        return known.0 != known.1;
    }
    let simple = |ty| {
        let written = scope::type_text(ty);
        classes::simple_name(&written).to_string()
    };
    simple(&returned) != simple(&declared)
}

/// The accessors a class declares, by the part of their names that is the
/// property's: `Name` for `getName`.
struct Accessors {
    getters: HashMap<String, SyntaxNode>,
    setters: HashSet<String>,
}

impl Accessors {
    fn of(types: &Types, class: &SyntaxNode) -> Accessors {
        let mut found = Accessors {
            getters: HashMap::new(),
            setters: HashSet::new(),
        };
        for member in ast::members(class) {
            if member.kind() != METHOD_DECL {
                continue;
            }
            let name = ast::name_text(&member);
            let property = |prefix| name.strip_prefix(prefix).map(str::to_string);
            let returns_nothing = ast::declared_type(&member)
                .is_none_or(|ty| types.written(&ty) == Type::Primitive("void"));
            match ast::params(&member).len() {
                0 if !returns_nothing => {
                    if let Some(property) = property("get").or_else(|| property("is")) {
                        found.getters.insert(property, member);
                    }
                }
                1 => found.setters.extend(property("set")),
                _ => {}
            }
        }
        found
    }
}

/// Reports what is wrong with the accessors of one property.
fn check_property(
    types: &Types,
    class: &SyntaxNode,
    declarator: &SyntaxNode,
    accessors: &Accessors,
    out: &mut Vec<Diagnostic>,
) {
    let (Some(field), Some(name)) = (declarator.parent(), ast::name(declarator)) else {
        return;
    };
    // `getaName` is the getter of `aName` by the letter of the conventions.
    let names = [capitalized(name.text()), name.text().to_string()];
    let getter = names.iter().find_map(|name| accessors.getters.get(name));
    let has_getter = getter.is_some() || is_generated(class, &field, "Getter");
    let has_setter = ast::has_modifier(&field, FINAL_KW)
        || is_generated(class, &field, "Setter")
        || names.iter().any(|name| accessors.setters.contains(name));
    let missing = match (has_getter, has_setter) {
        (true, true) => None,
        (false, true) => Some("getter"),
        (true, false) => Some("setter"),
        (false, false) => Some("getter and no setter"),
    };
    if let Some(missing) = missing {
        out.push(Diagnostic::new(
            &META,
            name.text_range(),
            format!("the property `{}` has no {missing}", name.text()),
        ));
    }
    let Some((getter, getter_name)) = getter.and_then(|node| Some((node, ast::name(node)?))) else {
        return;
    };
    let mut report = |problem: String| {
        out.push(Diagnostic::new(&META, getter_name.text_range(), problem));
    };
    if returns_other(types, getter, declarator) {
        report(format!(
            "the getter of `{0}` should return the type of `{0}`",
            name.text()
        ));
    }
    if types.variable_type(declarator).unboxed() == Some("boolean")
        && getter_name.text().starts_with("get")
    {
        report(format!(
            "the getter of a `boolean` should be called `is{}`",
            names[0]
        ));
    }
}

impl Rule for InvalidJavaBean {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let package = ast::package_name(ctx.root);
        if !ctx.options.list("packages").contains(&package) {
            return;
        }
        let classes = ctx
            .root
            .descendants()
            .filter(|node| node.kind() == CLASS_DECL);
        for class in classes {
            let Some(name) = ast::name(&class) else {
                continue;
            };
            let members = ast::members(&class);
            let mut constructors = members
                .iter()
                .filter(|member| member.kind() == CONSTRUCTOR_DECL)
                .peekable();
            if constructors.peek().is_some()
                && constructors.all(|constructor| !ast::params(constructor).is_empty())
            {
                out.push(Diagnostic::new(
                    &META,
                    name.text_range(),
                    format!(
                        "the bean `{}` has no constructor without parameters",
                        name.text()
                    ),
                ));
            }
            let types = ctx.types();
            if ctx.options.bool("ensure-serialization")
                && !types.is_a(&types.declared_by(&class), "java.io.Serializable")
            {
                out.push(Diagnostic::new(
                    &META,
                    name.text_range(),
                    format!("the bean `{}` is not `Serializable`", name.text()),
                ));
            }
            let accessors = Accessors::of(types, &class);
            for field in members.iter().filter(|member| {
                member.kind() == FIELD_DECL
                    && !ast::has_modifier(member, STATIC_KW)
                    && !ast::has_modifier(member, TRANSIENT_KW)
            }) {
                for declarator in field
                    .children()
                    .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                {
                    check_property(types, &class, &declarator, &accessors, out);
                }
            }
        }
    }
}
