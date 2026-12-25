//! A walk through a file that keeps track of the names in scope: for rules
//! that ask about every name in it, where looking around each one anew, as
//! `scope::resolve` does, would take too long.

use std::collections::HashMap;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextSize, WalkEvent, child_node, child_token};

use crate::ast;

/// How a name that is not a field comes to be in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Local {
    /// A parameter of a method or a constructor.
    Parameter,
    /// A local variable that is a statement of its own.
    Variable,
    /// Any other: a parameter of a lambda or a `catch`, the variable of a
    /// `for`, a resource, a pattern variable, or a component of the record
    /// whose compact constructor this is.
    Other,
    /// Not in scope here, but in a scope that has just ended, or as a field
    /// of a class inside a method. Checkstyle's `RedundantThis` takes these
    /// for variables.
    Nearby,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Field {
    pub(crate) is_static: bool,
    pub(crate) is_final: bool,
    pub(crate) is_private: bool,
    /// `final` and with a value from the start, which can make its name,
    /// though not `this.` and its name, a constant.
    pub(crate) may_be_constant: bool,
    /// A component of a record.
    pub(crate) is_component: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Method {
    pub(crate) is_static: bool,
    pub(crate) parameters: usize,
}

/// A type with a body, and what is declared in that.
#[derive(Debug)]
pub(crate) struct TypeFrame {
    /// Where its body starts, which tells it from every other type.
    pub(crate) start: TextSize,
    /// Empty for an anonymous class.
    pub(crate) name: String,
    pub(crate) fields: HashMap<String, Field>,
    pub(crate) methods: HashMap<String, Vec<Method>>,
}

#[derive(Debug)]
pub(crate) enum FrameKind {
    Type(TypeFrame),
    /// A method, a constructor, an initializer or the declaration of a
    /// field.
    Member {
        is_static: bool,
    },
    /// A `for`, whose variables Checkstyle takes to be in scope after it.
    Loop,
    Other,
}

/// A part of the file that names are declared in.
#[derive(Debug)]
pub(crate) struct Frame {
    pub(crate) node: SyntaxNode,
    pub(crate) kind: FrameKind,
    pub(crate) locals: HashMap<String, Local>,
}

fn type_frame(body: &SyntaxNode, owner: &SyntaxNode) -> TypeFrame {
    let mut frame = TypeFrame {
        start: body.text_range().start(),
        name: match owner.kind() {
            NEW_EXPR => String::new(),
            _ => ast::name_text(owner),
        },
        fields: HashMap::new(),
        methods: HashMap::new(),
    };
    if owner.kind() == RECORD_DECL {
        for component in ast::params(owner) {
            let field = Field {
                is_static: false,
                is_final: true,
                is_private: false,
                may_be_constant: false,
                is_component: true,
            };
            frame.fields.insert(ast::name_text(&component), field);
        }
    }
    let is_interface = matches!(owner.kind(), INTERFACE_DECL | ANNOTATION_TYPE_DECL);
    for member in body.children() {
        let is_static = ast::has_modifier(&member, STATIC_KW);
        match member.kind() {
            FIELD_DECL => {
                let is_final = is_interface || ast::has_modifier(&member, FINAL_KW);
                for variable in member
                    .children()
                    .filter(|c| c.kind() == VARIABLE_DECLARATOR)
                {
                    let field = Field {
                        is_static: is_static || is_interface,
                        is_final,
                        is_private: ast::has_modifier(&member, PRIVATE_KW),
                        may_be_constant: is_final && child_token(&variable, EQ).is_some(),
                        is_component: false,
                    };
                    frame.fields.insert(ast::name_text(&variable), field);
                }
            }
            METHOD_DECL => frame
                .methods
                .entry(ast::name_text(&member))
                .or_default()
                .push(Method {
                    is_static,
                    parameters: ast::params(&member).len(),
                }),
            _ => {}
        }
    }
    frame
}

fn frame(node: &SyntaxNode) -> Option<Frame> {
    let kind = match node.kind() {
        CLASS_BODY => FrameKind::Type(type_frame(node, &node.parent()?)),
        METHOD_DECL | CONSTRUCTOR_DECL | INITIALIZER_BLOCK | FIELD_DECL => FrameKind::Member {
            is_static: ast::has_modifier(node, STATIC_KW),
        },
        FOR_STMT | FOREACH_STMT => FrameKind::Loop,
        BLOCK | SWITCH_BLOCK | SWITCH_RULE | TRY_STMT | CATCH_CLAUSE | LAMBDA_EXPR => {
            FrameKind::Other
        }
        _ => return None,
    };
    Some(Frame {
        node: node.clone(),
        kind,
        locals: HashMap::new(),
    })
}

/// What is around a node, from the outermost frame to the innermost.
#[derive(Debug, Default)]
pub(crate) struct Frames(Vec<Frame>);

impl Frames {
    /// From the innermost to the outermost.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &Frame> {
        self.0.iter().rev()
    }

    /// The method, constructor, initializer or field the node is in.
    pub(crate) fn member(&self) -> Option<&Frame> {
        self.iter()
            .find(|frame| matches!(frame.kind, FrameKind::Member { .. }))
    }

    /// The type around the node that has the field `name`, with whether it
    /// is the innermost type there.
    pub(crate) fn type_with_field(&self, name: &str) -> Option<(&TypeFrame, Field, bool)> {
        let mut is_innermost = true;
        for frame in self.iter() {
            if let FrameKind::Type(ty) = &frame.kind {
                if let Some(field) = ty.fields.get(name) {
                    return Some((ty, *field, is_innermost));
                }
                is_innermost = false;
            }
        }
        None
    }

    /// The innermost type around the node that has a private field `name`.
    pub(crate) fn type_with_private_field(&self, name: &str) -> Option<&TypeFrame> {
        self.iter().find_map(|frame| match &frame.kind {
            FrameKind::Type(ty) if ty.fields.get(name)?.is_private => Some(ty),
            _ => None,
        })
    }

    /// The variable a name is before it is a field, and the frame that
    /// declares it. A variable around a class is hidden by its fields.
    pub(crate) fn variable(&self, name: &str) -> Option<(Local, &Frame)> {
        for frame in self.iter() {
            match frame.locals.get(name) {
                Some(Local::Nearby) | None => {}
                Some(local) => return Some((*local, frame)),
            }
            if let FrameKind::Type(ty) = &frame.kind
                && ty.fields.contains_key(name)
            {
                return None;
            }
        }
        None
    }

    /// Whether the innermost frame is, or is in, the code of a member.
    fn in_code(&self) -> bool {
        self.iter().any(|frame| {
            matches!(frame.kind, FrameKind::Member { .. }) && frame.node.kind() != FIELD_DECL
        })
    }

    fn declare(&mut self, name: String, local: Local) {
        if let Some(frame) = self.0.last_mut() {
            frame.locals.insert(name, local);
        }
    }

    /// Notes a name that is near the scope around the innermost frame,
    /// unless it is declared there already.
    fn declare_nearby(&mut self, name: String) {
        let around = self
            .0
            .iter_mut()
            .rev()
            .skip(1)
            .find(|frame| !matches!(frame.kind, FrameKind::Loop));
        if let Some(frame) = around {
            frame.locals.entry(name).or_insert(Local::Nearby);
        }
    }

    /// Takes note of what `node` declares.
    fn enter(&mut self, node: &SyntaxNode) {
        // What a `try` opened is closed before its other clauses run.
        if matches!(node.kind(), CATCH_CLAUSE | FINALLY_CLAUSE)
            && let Some(resources) = self.0.last_mut()
        {
            for local in resources.locals.values_mut() {
                *local = Local::Nearby;
            }
        }
        if let Some(frame) = frame(node) {
            self.push(frame);
            return;
        }
        let parent = node.parent().map(|parent| parent.kind());
        match node.kind() {
            VARIABLE_DECLARATOR if parent == Some(FIELD_DECL) => {
                // Under the field itself comes the type it is in.
                let ty = self.0.len().checked_sub(2);
                if self.in_code()
                    && let Some(frame) = ty.and_then(|index| self.0.get_mut(index))
                {
                    let name = ast::name_text(node);
                    frame.locals.entry(name).or_insert(Local::Nearby);
                }
            }
            VARIABLE_DECLARATOR => {
                let in_loop = self
                    .0
                    .last()
                    .is_some_and(|frame| matches!(frame.kind, FrameKind::Loop));
                if in_loop {
                    self.declare(ast::name_text(node), Local::Other);
                    self.declare_nearby(ast::name_text(node));
                } else {
                    self.declare(ast::name_text(node), Local::Variable);
                }
            }
            PARAM => {
                let owner = node.ancestors().skip(1).find(|n| n.kind() != PARAM_LIST);
                match owner.map(|owner| owner.kind()) {
                    Some(METHOD_DECL | CONSTRUCTOR_DECL) => {
                        self.declare(ast::name_text(node), Local::Parameter);
                    }
                    Some(RECORD_DECL) => {}
                    _ => self.declare(ast::name_text(node), Local::Other),
                }
            }
            RESOURCE if child_token(node, EQ).is_some() => {
                self.declare(ast::name_text(node), Local::Other);
            }
            TYPE_PATTERN => {
                // One in the head of a `for` can be in scope after it.
                let name = ast::name_text(node);
                let around = self
                    .0
                    .iter_mut()
                    .rev()
                    .find(|frame| !matches!(frame.kind, FrameKind::Loop));
                if let Some(frame) = around {
                    frame.locals.insert(name.clone(), Local::Other);
                    if frame.node.kind() == SWITCH_RULE {
                        self.declare_nearby(name);
                    }
                }
            }
            _ => {}
        }
    }

    fn push(&mut self, mut frame: Frame) {
        let node = &frame.node;
        let is_compact = node.kind() == CONSTRUCTOR_DECL && child_node(node, PARAM_LIST).is_none();
        if let Some(record) = node.ancestors().nth(2).filter(|_| is_compact) {
            for component in ast::params(&record) {
                let name = ast::name_text(&component);
                frame.locals.insert(name, Local::Other);
            }
        }
        if let FrameKind::Type(ty) = &frame.kind
            && self.in_code()
        {
            for (name, field) in &ty.fields {
                if field.is_component {
                    frame.locals.insert(name.clone(), Local::Nearby);
                }
            }
        }
        self.0.push(frame);
    }

    fn leave(&mut self, node: &SyntaxNode) {
        if self.0.last().is_some_and(|frame| frame.node == *node) {
            self.0.pop();
        }
    }
}

/// Calls `visit` for every node of a file, in order, with what is around it
/// and declared before it.
pub(crate) fn walk(root: &SyntaxNode, mut visit: impl FnMut(&SyntaxNode, &Frames)) {
    let mut frames = Frames::default();
    for event in root.preorder() {
        match event {
            WalkEvent::Enter(node) => {
                frames.enter(&node);
                visit(&node, &frames);
            }
            WalkEvent::Leave(node) => frames.leave(&node),
        }
    }
}
