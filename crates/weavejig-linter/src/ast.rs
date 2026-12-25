//! Helpers for reading the syntax tree, shared by the rules.
//!
//! The tree is untyped: a declaration's name is an `IDENT` token among its
//! children, its modifiers a `MODIFIERS` node. These functions give those
//! shapes names, so that rules do not each index into children.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use weavejig_syntax::{
    NodeOrToken, SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, first_token,
    significant_children,
};

/// The kinds of node that declare a type.
pub(crate) const TYPE_DECLS: &[SyntaxKind] = &[
    CLASS_DECL,
    INTERFACE_DECL,
    ENUM_DECL,
    RECORD_DECL,
    ANNOTATION_TYPE_DECL,
];

/// The direct child tokens of `node` that are not whitespace or comments.
pub(crate) fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> {
    node.children_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
}

/// The `MODIFIERS` of a declaration, parameter or variable.
pub(crate) fn modifiers(node: &SyntaxNode) -> Option<SyntaxNode> {
    child_node(node, MODIFIERS)
}

/// The modifier keyword `kind` of `node`, if it has it.
pub(crate) fn modifier(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxToken> {
    tokens(&modifiers(node)?).find(|token| token.kind() == kind)
}

pub(crate) fn has_modifier(node: &SyntaxNode, kind: SyntaxKind) -> bool {
    modifier(node, kind).is_some()
}

/// The `sealed` of a declaration; in `non-sealed`, the word follows a `-`.
pub(crate) fn sealed_modifier(node: &SyntaxNode) -> Option<SyntaxToken> {
    tokens(&modifiers(node)?).find(|token| {
        token.kind() == IDENT
            && token.text() == "sealed"
            && token
                .prev_token()
                .is_none_or(|before| before.kind() != MINUS)
    })
}

/// The annotations of a declaration, parameter or variable.
pub(crate) fn annotations(node: &SyntaxNode) -> Vec<SyntaxNode> {
    modifiers(node)
        .map(|modifiers| {
            modifiers
                .children()
                .filter(|child| child.kind() == ANNOTATION)
                .collect()
        })
        .unwrap_or_default()
}

/// The name of an annotation as written, such as `Override` or
/// `java.lang.Override`.
pub(crate) fn annotation_name(annotation: &SyntaxNode) -> String {
    child_node(annotation, NAME)
        .map(|name| compact(&name))
        .unwrap_or_default()
}

/// Whether `node` has an annotation whose simple name is `simple`.
pub(crate) fn has_annotation(node: &SyntaxNode, simple: &str) -> bool {
    annotations(node).iter().any(|annotation| {
        let name = annotation_name(annotation);
        name == simple
            || (name.ends_with(simple) && name[..name.len() - simple.len()].ends_with('.'))
    })
}

/// The text of `node` without whitespace and comments.
pub(crate) fn compact(node: &SyntaxNode) -> String {
    node.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_string())
        .collect()
}

/// The name of a declaration: of a type, method, constructor, enum constant,
/// variable declarator, parameter, type parameter or pattern.
pub(crate) fn name(node: &SyntaxNode) -> Option<SyntaxToken> {
    let mut idents = tokens(node).filter(|token| token.kind() == IDENT);
    match node.kind() {
        // `record` is a contextual keyword, lexed as an identifier.
        RECORD_DECL => idents.nth(1),
        _ => idents.next(),
    }
}

pub(crate) fn name_text(node: &SyntaxNode) -> String {
    name(node)
        .map(|token| token.text().to_string())
        .unwrap_or_default()
}

/// The nearest enclosing type declaration, or the body of an anonymous class
/// or enum constant, whichever is innermost.
pub(crate) fn enclosing_type(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors().skip(1).find(|ancestor| {
        ancestor.kind().is_type_decl()
            || matches!(ancestor.kind(), NEW_EXPR | ENUM_CONSTANT)
                && child_node(ancestor, CLASS_BODY).is_some()
    })
}

/// The type a member is declared in: the parent of its `CLASS_BODY`.
pub(crate) fn owner(member: &SyntaxNode) -> Option<SyntaxNode> {
    member
        .parent()
        .filter(|body| body.kind() == CLASS_BODY)
        .and_then(|body| body.parent())
}

/// Whether code outside the package can see `class`: it and every type
/// around it is public or protected. Members of an interface are public
/// without saying so.
pub(crate) fn is_visible_outside(class: &SyntaxNode) -> bool {
    let mut current = class.clone();
    loop {
        let owner = owner(&current);
        let implicit = owner.as_ref().is_some_and(is_interface);
        if !implicit && !has_modifier(&current, PUBLIC_KW) && !has_modifier(&current, PROTECTED_KW)
        {
            return false;
        }
        match owner {
            Some(owner) if owner.kind().is_type_decl() => current = owner,
            // A local or anonymous class is not visible at all.
            Some(_) => return false,
            None => {
                return current
                    .parent()
                    .is_some_and(|p| p.kind() == COMPILATION_UNIT);
            }
        }
    }
}

/// The members of a type declaration (or of an anonymous class body).
pub(crate) fn members(ty: &SyntaxNode) -> Vec<SyntaxNode> {
    child_node(ty, CLASS_BODY)
        .map(|body| body.children().collect())
        .unwrap_or_default()
}

/// Whether members of `ty` are implicitly public, as in an interface or an
/// annotation type.
pub(crate) fn is_interface(ty: &SyntaxNode) -> bool {
    matches!(ty.kind(), INTERFACE_DECL | ANNOTATION_TYPE_DECL)
}

/// The parameters of a method, constructor, record or lambda.
pub(crate) fn params(node: &SyntaxNode) -> Vec<SyntaxNode> {
    node.children()
        .find(|child| matches!(child.kind(), PARAM_LIST | LAMBDA_PARAMS))
        .map(|list| {
            list.children()
                .filter(|child| child.kind() == PARAM)
                .collect()
        })
        .unwrap_or_default()
}

/// The body of a method, constructor, lambda, loop or `catch`.
pub(crate) fn body(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.children().filter(|child| child.kind() == BLOCK).last()
}

/// The declared type of a field, variable, parameter or method.
pub(crate) fn declared_type(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.children().find(|child| is_type(child.kind()))
}

pub(crate) fn is_type(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        PRIMITIVE_TYPE | NAMED_TYPE | ARRAY_TYPE | UNION_TYPE | INTERSECTION_TYPE | WILDCARD_TYPE
    )
}

/// The statements of a block, switch group or switch rule: its child nodes
/// other than case labels.
pub(crate) fn statements(node: &SyntaxNode) -> Vec<SyntaxNode> {
    node.children()
        .filter(|child| child.kind() != CASE_LABEL)
        .collect()
}

/// `expr` without any parentheses around it.
pub(crate) fn unparenthesized(expr: &SyntaxNode) -> SyntaxNode {
    let mut current = expr.clone();
    while current.kind() == PAREN_EXPR {
        match current.children().next() {
            Some(inner) => current = inner,
            None => break,
        }
    }
    current
}

/// The literal token of a `LITERAL` expression.
pub(crate) fn literal(expr: &SyntaxNode) -> Option<SyntaxToken> {
    (expr.kind() == LITERAL)
        .then(|| tokens(expr).next())
        .flatten()
}

pub(crate) fn is_literal(expr: &SyntaxNode, kind: SyntaxKind) -> bool {
    literal(expr).is_some_and(|token| token.kind() == kind)
}

/// The operator of a binary, prefix, postfix or assignment expression: its
/// direct child tokens, which are several for a shift (`>` `>`).
pub(crate) fn operator(expr: &SyntaxNode) -> String {
    tokens(expr).map(|token| token.text().to_string()).collect()
}

/// The token Checkstyle has an expression at, which is where it reports
/// one: the root of its tree. For `a + b` that is the `+`, for `a.b` the
/// dot, for a call its `(`; an expression that starts with what makes it
/// what it is (`new`, a cast, a literal) is at its first token.
pub(crate) fn root_token(expr: &SyntaxNode) -> Option<SyntaxToken> {
    match expr.kind() {
        BINARY_EXPR | ASSIGN_EXPR | INSTANCEOF_EXPR | POSTFIX_EXPR | CONDITIONAL_EXPR
        | FIELD_ACCESS | ARRAY_ACCESS | LAMBDA_EXPR | METHOD_REF | CLASS_LITERAL => {
            tokens(expr).next()
        }
        METHOD_CALL => child_node(expr, ARG_LIST).and_then(|list| first_token(&list)),
        _ => first_token(expr),
    }
}

/// The name a method call invokes, and its argument list.
pub(crate) fn call(expr: &SyntaxNode) -> Option<(SyntaxToken, SyntaxNode)> {
    if expr.kind() != METHOD_CALL {
        return None;
    }
    let name = tokens(expr).filter(|token| token.kind() == IDENT).last()?;
    Some((name, child_node(expr, ARG_LIST)?))
}

/// The arguments of an argument list.
pub(crate) fn arguments(list: &SyntaxNode) -> Vec<SyntaxNode> {
    list.children().collect()
}

/// The receiver of a method call or field access: the expression before the
/// last `.`, if there is one.
pub(crate) fn receiver(expr: &SyntaxNode) -> Option<SyntaxNode> {
    match significant_children(expr).next()? {
        NodeOrToken::Node(node) if node.kind() != ARG_LIST && node.kind() != TYPE_ARGS => {
            Some(node)
        }
        _ => None,
    }
}

/// The Javadoc comment of a declaration: the last `/** */` comment between
/// the previous sibling and the declaration.
pub(crate) fn javadoc(node: &SyntaxNode) -> Option<SyntaxToken> {
    let mut previous = node.prev_sibling_or_token();
    while let Some(element) = previous {
        let token = element.as_token()?;
        match token.kind() {
            BLOCK_COMMENT if crate::javadoc::is_javadoc(token.text()) => {
                return Some(token.clone());
            }
            WHITESPACE | BLOCK_COMMENT | LINE_COMMENT => {}
            _ => return None,
        }
        previous = token.prev_sibling_or_token();
    }
    None
}

/// Whether a declaration has a Javadoc comment, of either kind: `/** */`
/// or, in Markdown, `///`.
pub(crate) fn is_documented(node: &SyntaxNode) -> bool {
    javadoc(node).is_some() || markdown(node).is_some()
}

/// The last `///` lines between the previous sibling and the declaration,
/// which document it if no `/** */` comment does. A line of only slashes
/// is there to look at.
pub(crate) fn markdown(node: &SyntaxNode) -> Option<String> {
    std::iter::successors(node.prev_sibling_or_token(), |element| {
        element.prev_sibling_or_token()
    })
    .map_while(|element| {
        element
            .into_token()
            .filter(|token| token.kind().is_trivia())
    })
    .find(crate::javadoc::starts_markdown)
    .map(|first| crate::javadoc::markdown_text(&first))
    .filter(|text| !text.trim().is_empty())
}

/// An import declaration, taken apart.
pub(crate) struct Import {
    pub(crate) is_static: bool,
    /// The dotted name, without `.*`.
    pub(crate) name: String,
    pub(crate) is_wildcard: bool,
}

impl Import {
    /// The name the import brings into scope; `None` for a wildcard.
    pub(crate) fn simple_name(&self) -> Option<&str> {
        (!self.is_wildcard).then(|| self.name.rsplit('.').next().unwrap_or(&self.name))
    }

    /// What the name is imported from: the package of a type import, the
    /// type of a static one, and the whole name of a wildcard.
    pub(crate) fn qualifier(&self) -> &str {
        if self.is_wildcard {
            return &self.name;
        }
        self.name
            .rsplit_once('.')
            .map_or("", |(qualifier, _)| qualifier)
    }
}

pub(crate) fn import(node: &SyntaxNode) -> Option<Import> {
    if node.kind() != IMPORT_DECL {
        return None;
    }
    Some(Import {
        is_static: tokens(node).any(|token| token.kind() == STATIC_KW),
        name: compact(&child_node(node, NAME)?),
        is_wildcard: tokens(node).any(|token| token.kind() == STAR),
    })
}

/// The fields a class declares: their declarators, and a record's
/// components.
pub(crate) fn fields(class: &SyntaxNode) -> Vec<SyntaxNode> {
    let components = match class.kind() {
        RECORD_DECL => params(class),
        _ => Vec::new(),
    };
    members(class)
        .iter()
        .filter(|member| member.kind() == FIELD_DECL)
        .flat_map(SyntaxNode::children)
        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
        .chain(components)
        .collect()
}

/// The properties that the fields of a class hold, in lower case: `size`
/// for a field called `size`, `_size` or `m_size`.
pub(crate) fn properties(class: &SyntaxNode) -> HashSet<String> {
    let property = |field: &SyntaxNode| {
        let name = name_text(field);
        let plain = ["m_", "_"]
            .iter()
            .find_map(|prefix| name.strip_prefix(prefix));
        plain.unwrap_or(&name).to_lowercase()
    };
    fields(class).iter().map(property).collect()
}

/// Whether a method is the getter or setter of one of the `properties` of
/// its class, going by its name: `getSize()`, `isEmpty()` and
/// `setSize(…)`, or plainly `size()`.
pub(crate) fn is_property_accessor(method: &SyntaxNode, properties: &HashSet<String>) -> bool {
    let returned = declared_type(method).map_or("void".to_string(), |ty| compact(&ty));
    let prefixes: &[&str] = match params(method).len() {
        0 if returned == "boolean" => &["get", "is"],
        0 if returned != "void" => &["get"],
        1 if returned == "void" => &["set"],
        _ => return false,
    };
    let name = name_text(method);
    let property = prefixes
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .filter(|rest| rest.starts_with(|first: char| !first.is_lowercase()));
    properties.contains(&property.unwrap_or(&name).to_lowercase())
}

/// The imports of a compilation unit.
pub(crate) fn imports(root: &SyntaxNode) -> Vec<(SyntaxNode, Import)> {
    root.children()
        .filter_map(|child| Some((child.clone(), import(&child)?)))
        .collect()
}

/// The compilation unit that `node` is in.
pub(crate) fn root(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors().last().unwrap_or_else(|| node.clone())
}

/// The name of the file's package; empty for the unnamed package.
pub(crate) fn package_name(root: &SyntaxNode) -> String {
    names(root).package.clone()
}

/// What a file declares and imports, for the lookups of names that rules
/// make over and over.
pub(crate) struct Names {
    pub(crate) package: String,
    pub(crate) imports: Vec<Import>,
    types: HashMap<String, Vec<SyntaxNode>>,
    /// What each class has in its body, anonymous classes included.
    members: HashMap<SyntaxNode, Members>,
    /// The names of all variables: fields, locals, parameters, resources.
    variables: HashSet<String>,
    /// The names of the variables that patterns introduce.
    patterns: HashSet<String>,
}

/// The members of a class by name.
#[derive(Default)]
struct Members {
    /// The declarators of the fields, and the components of a record.
    fields: HashMap<String, SyntaxNode>,
    methods: HashSet<String>,
}

impl Members {
    fn of(class: &SyntaxNode) -> Members {
        let mut found = Members::default();
        for field in fields(class) {
            found.fields.entry(name_text(&field)).or_insert(field);
        }
        for member in members(class) {
            if member.kind() == METHOD_DECL {
                found.methods.insert(name_text(&member));
            }
        }
        found
    }
}

impl Names {
    /// The types the file declares under a simple name, nested ones included.
    pub(crate) fn types(&self, simple: &str) -> &[SyntaxNode] {
        self.types.get(simple).map_or(&[], Vec::as_slice)
    }

    /// Whether anything in the file declares a variable `name`.
    pub(crate) fn has_variable(&self, name: &str) -> bool {
        self.variables.contains(name)
    }

    /// Whether any pattern in the file introduces a variable `name`.
    pub(crate) fn has_pattern_variable(&self, name: &str) -> bool {
        self.patterns.contains(name)
    }

    /// The field `name` that a class declares: its declarator, or the
    /// component of a record. A class is a type declaration, or the object
    /// creation or enum constant that has its body.
    pub(crate) fn field(&self, class: &SyntaxNode, name: &str) -> Option<&SyntaxNode> {
        self.members.get(class)?.fields.get(name)
    }

    /// Whether a class declares a method `name`.
    pub(crate) fn has_method(&self, class: &SyntaxNode, name: &str) -> bool {
        self.members
            .get(class)
            .is_some_and(|members| members.methods.contains(name))
    }

    /// The class a simple name was imported as, unless with a `*`.
    pub(crate) fn imported(&self, simple: &str) -> Option<&str> {
        self.imports
            .iter()
            .find(|import| !import.is_static && import.simple_name() == Some(simple))
            .map(|import| import.name.as_str())
    }
}

thread_local! {
    /// The names of the file asked about last: rules ask about one file at
    /// a time.
    static NAMES: RefCell<Option<(SyntaxNode, Rc<Names>)>> = const { RefCell::new(None) };
}

/// The names in the tree under `root`.
pub(crate) fn names(root: &SyntaxNode) -> Rc<Names> {
    let known = NAMES.with_borrow(|names| {
        names
            .as_ref()
            .filter(|(of, _)| of == root)
            .map(|(_, names)| Rc::clone(names))
    });
    known.unwrap_or_else(|| {
        let mut types: HashMap<String, Vec<SyntaxNode>> = HashMap::new();
        let mut members = HashMap::new();
        let mut variables = HashSet::new();
        let mut patterns = HashSet::new();
        for node in root.descendants() {
            match node.kind() {
                VARIABLE_DECLARATOR | PARAM | RESOURCE => {
                    variables.insert(name_text(&node));
                }
                TYPE_PATTERN => {
                    let name = name_text(&node);
                    variables.insert(name.clone());
                    patterns.insert(name);
                }
                NEW_EXPR | ENUM_CONSTANT if child_node(&node, CLASS_BODY).is_some() => {
                    members.insert(node.clone(), Members::of(&node));
                }
                kind if kind.is_type_decl() => {
                    members.insert(node.clone(), Members::of(&node));
                    types.entry(name_text(&node)).or_default().push(node);
                }
                _ => {}
            }
        }
        let names = Rc::new(Names {
            package: child_node(root, PACKAGE_DECL)
                .and_then(|package| child_node(&package, NAME))
                .map(|name| compact(&name))
                .unwrap_or_default(),
            imports: root.children().filter_map(|child| import(&child)).collect(),
            types,
            members,
            variables,
            patterns,
        });
        NAMES.replace(Some((root.clone(), Rc::clone(&names))));
        names
    })
}

/// Lets go of the tree that [`names`] was asked about last.
pub(crate) fn forget_names() {
    NAMES.take();
}

/// How widely a declaration can be seen, widest first. This is Checkstyle's
/// notion of scope, which its Javadoc checks are configured with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scope {
    /// Matches no declaration: a way to switch a scope option off.
    Nothing,
    Public,
    Protected,
    Package,
    Private,
    /// Inside an anonymous class.
    AnonInner,
}

impl Scope {
    /// A scope by the name configuration gives it.
    pub(crate) fn named(name: &str) -> Option<Scope> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "nothing" => Scope::Nothing,
            "public" => Scope::Public,
            "protected" => Scope::Protected,
            "package" => Scope::Package,
            "private" => Scope::Private,
            "anoninner" => Scope::AnonInner,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Scope::Nothing => "nothing",
            Scope::Public => "public",
            Scope::Protected => "protected",
            Scope::Package => "package",
            Scope::Private => "private",
            Scope::AnonInner => "anoninner",
        }
    }

    /// Whether a declaration of this scope is one of those `limit` asks
    /// for: `public` is in `protected`, which is in `package`, and so on.
    pub(crate) fn is_in(self, limit: Scope) -> bool {
        self <= limit
    }
}

/// The scope a declaration is written with: its access modifier, or what
/// the language gives it without one. Members of interfaces and annotation
/// types are public, an enum's constructors are private, and an enum
/// constant is as visible as its enum.
pub(crate) fn declared_scope(node: &SyntaxNode) -> Scope {
    if has_modifier(node, PUBLIC_KW) {
        return Scope::Public;
    }
    if has_modifier(node, PROTECTED_KW) {
        return Scope::Protected;
    }
    if has_modifier(node, PRIVATE_KW) {
        return Scope::Private;
    }
    let owner = owner(node);
    match (node.kind(), owner) {
        (ENUM_CONSTANT, Some(owner)) => declared_scope(&owner),
        (CONSTRUCTOR_DECL, Some(owner)) if owner.kind() == ENUM_DECL => Scope::Private,
        (_, Some(owner)) if is_interface(&owner) => Scope::Public,
        _ => Scope::Package,
    }
}

/// The narrowest scope among the types around a declaration: `None` for a
/// top-level type. The body of an anonymous class is narrower than anything
/// that can be written.
pub(crate) fn surrounding_scope(node: &SyntaxNode) -> Option<Scope> {
    node.ancestors()
        .skip(1)
        .filter_map(|ancestor| {
            if ancestor.kind().is_type_decl() {
                Some(declared_scope(&ancestor))
            } else if ancestor.kind() == NEW_EXPR && child_node(&ancestor, CLASS_BODY).is_some() {
                Some(Scope::AnonInner)
            } else {
                None
            }
        })
        .max()
}

/// How an `exclude-scope` option takes a scope out of what `scope` asks
/// for. Checkstyle's checks do not agree on this, and each rule follows the
/// check it mirrors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Exclude {
    /// The declaration, or the types around it, are exactly that scope.
    Exactly(Scope),
    /// The declaration and the types around it are all within that scope.
    Within(Scope),
}

/// Whether a declaration is one a scope option asks for: both it and the
/// types around it are within `scope`, and `exclude` does not take it out.
pub(crate) fn in_scope(node: &SyntaxNode, scope: Scope, exclude: Option<Exclude>) -> bool {
    let own = declared_scope(node);
    let around = surrounding_scope(node);
    let excluded = match exclude {
        None => false,
        Some(Exclude::Exactly(exclude)) => own == exclude || around == Some(exclude),
        Some(Exclude::Within(exclude)) => {
            own.is_in(exclude) && around.is_none_or(|around| around.is_in(exclude))
        }
    };
    own.is_in(scope) && around.is_none_or(|around| around.is_in(scope)) && !excluded
}

/// Whether a declaration is inside a block of code: the body of a method,
/// an initializer or a lambda. The body of an anonymous class that
/// initializes a field is not one.
pub(crate) fn is_local(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .any(|ancestor| ancestor.kind() == BLOCK)
}

/// Whether a declaration has an annotation written exactly as one of
/// `names`: `Override` does not match `@java.lang.Override`.
pub(crate) fn has_annotation_written(node: &SyntaxNode, names: &[String]) -> bool {
    annotations(node)
        .iter()
        .any(|annotation| names.contains(&annotation_name(annotation)))
}

/// The kind of declaration a node is, as the `tokens` options of rules
/// name them. A resource that only names a variable declares nothing.
pub(crate) fn declaration_kind(node: &SyntaxNode) -> Option<&'static str> {
    let in_kind = |kind: SyntaxKind| {
        node.parent()
            .and_then(|list| list.parent())
            .is_some_and(|holder| holder.kind() == kind)
    };
    Some(match node.kind() {
        CLASS_DECL => "class",
        INTERFACE_DECL => "interface",
        ENUM_DECL => "enum",
        ANNOTATION_TYPE_DECL => "annotation",
        RECORD_DECL => "record",
        ENUM_CONSTANT => "enum-constant",
        METHOD_DECL if owner(node).is_some_and(|ty| ty.kind() == ANNOTATION_TYPE_DECL) => {
            "annotation-field"
        }
        METHOD_DECL => "method",
        CONSTRUCTOR_DECL if child_node(node, PARAM_LIST).is_none() => "compact-constructor",
        CONSTRUCTOR_DECL => "constructor",
        FIELD_DECL | LOCAL_VAR_DECL => "variable",
        PARAM if in_kind(RECORD_DECL) => "record-component",
        PARAM => "parameter",
        TYPE_PATTERN => "pattern-variable",
        RESOURCE => "resource",
        LAMBDA_EXPR => "lambda",
        INITIALIZER_BLOCK if has_modifier(node, STATIC_KW) => "static-init",
        INITIALIZER_BLOCK => "instance-init",
        _ => return None,
    })
}

/// Whether a rule's `tokens` option names the kind of declaration `node`
/// is.
pub(crate) fn in_tokens(tokens: &[String], node: &SyntaxNode) -> bool {
    declaration_kind(node).is_some_and(|kind| tokens.iter().any(|token| token == kind))
}
