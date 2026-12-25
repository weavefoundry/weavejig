//! What becomes of the values given to variables, within one file.
//!
//! The code of each method, constructor and lambda is turned into a graph
//! of blocks: runs of reads and writes of variables, with an edge for each
//! way the code can go on. Walking the graph backwards answers questions
//! such as "may this value still be read?" for all variables at once. The
//! initializers of a class form one graph with its constructors, since one
//! runs after the other.
//!
//! Where the graph is less exact than the language, it has too many ways
//! to go on rather than too few, so that a value it says is never read
//! really is not. The one exception is that a call throws nothing unless a
//! `try` is there to catch it.

use std::collections::{HashMap, HashSet};

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, child_node};

use crate::{ast, classes, scope};

/// How a variable is declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Field,
    Local,
    Resource,
    LoopVariable,
    CaughtException,
    /// Of a method or constructor.
    Parameter,
    /// A pattern, the parameter of a lambda or a component of a record:
    /// its value comes with the construct, needed or not.
    Given,
}

/// Whether every way through some code assigns a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Assigned {
    Always,
    Sometimes,
    Never,
}

#[derive(Debug)]
pub(crate) struct Variable {
    /// The declarator, parameter, resource or pattern that names it.
    pub(crate) node: SyntaxNode,
    pub(crate) kind: Kind,
    is_static: bool,
    /// The class it is a field of, and the top-level class around that.
    class: usize,
    top: usize,
    /// Whether its own name is used to read it, anywhere.
    pub(crate) is_read: bool,
    /// Of a field: whether a lambda, or a class inside this one, uses it.
    pub(crate) is_captured: bool,
    /// Of a field: whether a method reads it before giving it a value.
    pub(crate) is_read_first: bool,
    /// Of a field: whether it is written anywhere but in the initializers
    /// and constructors for objects of its class, or there in a way that a
    /// final field cannot be: `Outer.this.f = 1`, or `f++`.
    pub(crate) is_written_later: bool,
    /// Of a field: whether an assignment, other than its initializer, may
    /// be followed by another while an object is constructed.
    pub(crate) is_assigned_twice: bool,
    /// Of a field: whether constructing an object assigns it, not counting
    /// its initializer.
    pub(crate) is_assigned: Assigned,
}

/// A value given to a variable.
#[derive(Debug)]
pub(crate) struct Assignment {
    pub(crate) variable: usize,
    /// The declaration, for the value the variable starts with; or else
    /// the assignment, increment or decrement.
    pub(crate) node: SyntaxNode,
    pub(crate) is_initial: bool,
    /// Whether the value may be read. The value a field has when a method
    /// ends counts as read, and so does that of any field where a method
    /// of the same object is called or `this` is passed on.
    pub(crate) is_read: bool,
    /// Whether another value may take its place before it is read.
    pub(crate) is_overwritten: bool,
}

/// A use of a member as `x.name`, where `x` is not the object itself.
#[derive(Debug, PartialEq, Eq, Hash)]
struct OutsideUse {
    /// The top-level class it is in: private members are not used outside
    /// their own.
    top: usize,
    /// The simple name of the class of `x`, if the file says.
    class: Option<String>,
    writes: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Flow {
    pub(crate) variables: Vec<Variable>,
    pub(crate) assignments: Vec<Assignment>,
    /// By the name of the member.
    outside: HashMap<String, HashSet<OutsideUse>>,
    /// The superclass of each class of the file that names one, by simple
    /// names.
    superclasses: HashMap<String, String>,
}

impl Flow {
    /// Whether the field `variable`, of the class `owner`, may be
    /// used through another object than `this`; and whether it may be
    /// written so.
    pub(crate) fn outside_use(&self, variable: &Variable, owner: &SyntaxNode) -> (bool, bool) {
        let Some(uses) = self.outside.get(&ast::name_text(&variable.node)) else {
            return (false, false);
        };
        let owner = ast::name_text(owner);
        let mut found = (false, false);
        for one in uses {
            let may_be_it = one
                .class
                .as_ref()
                .is_none_or(|class| self.lineage(class).any(|class| *class == owner));
            if one.top == variable.top && may_be_it {
                found = (true, found.1 || one.writes);
            }
        }
        found
    }

    /// The simple names of a class and its superclasses, as far as they are
    /// in this file.
    fn lineage<'a>(&'a self, class: &'a String) -> impl Iterator<Item = &'a String> {
        std::iter::successors(Some(class), |class| self.superclasses.get(*class)).take(MAX_LINEAGE)
    }
}

/// How many superclasses to follow, in case they go in circles.
const MAX_LINEAGE: usize = 20;

pub(crate) fn of(root: &SyntaxNode) -> Flow {
    let mut builder = Builder::default();
    for declaration in root.children().filter(|node| node.kind().is_type_decl()) {
        builder.class(&declaration);
    }
    builder.flow
}

// --- The graph ----------------------------------------------------------------

/// Something the code does to a variable, given by its number in the unit.
#[derive(Debug, Clone, Copy)]
enum Event {
    Read(usize),
    Write {
        slot: usize,
        assignment: usize,
        /// Whether this is the value the variable starts with.
        is_initial: bool,
    },
    /// A call that may read every field: of the object, of the class, or
    /// both.
    ReadFields {
        of_object: bool,
        of_class: bool,
    },
}

#[derive(Debug, Default)]
struct Block {
    events: Vec<Event>,
    next: Vec<usize>,
    /// Whether the code can get here at all.
    is_reachable: bool,
}

/// A set of variables by number, as bits.
type Bits = Vec<u64>;

fn set(bits: &mut [u64], at: usize) {
    bits[at / 64] |= 1 << (at % 64);
}

fn unset(bits: &mut [u64], at: usize) {
    bits[at / 64] &= !(1 << (at % 64));
}

fn has(bits: &[u64], at: usize) -> bool {
    bits[at / 64] >> (at % 64) & 1 == 1
}

fn add(bits: &mut [u64], more: &[u64]) {
    for (word, more) in bits.iter_mut().zip(more) {
        *word |= more;
    }
}

/// Finds which variables have some property at the end of each block, where
/// `at_exit` have it at the end of the code, and `before` tells from those
/// that have it after an event which have it before.
fn solve(
    blocks: &[Block],
    exit: usize,
    at_exit: &Bits,
    before: &impl Fn(&mut [u64], Event),
) -> Vec<Bits> {
    let mut starts: Vec<Bits> = vec![vec![0; at_exit.len()]; blocks.len()];
    let mut ends = starts.clone();
    ends[exit].clone_from(at_exit);
    // Blocks are numbered roughly in the order they run, so going back
    // through them settles all but the loops at once.
    loop {
        let mut changed = false;
        for (at, block) in blocks.iter().enumerate().rev() {
            for next in &block.next {
                let start = std::mem::take(&mut starts[*next]);
                add(&mut ends[at], &start);
                starts[*next] = start;
            }
            let mut state = ends[at].clone();
            for event in block.events.iter().rev() {
                before(&mut state, *event);
            }
            if state != starts[at] {
                starts[at] = state;
                changed = true;
            }
        }
        if !changed {
            return ends;
        }
    }
}

/// Whether nothing but the next update may read what a counter counts.
fn counts_for_nothing(counter: &Counter, blocks: &[Block]) -> bool {
    let mut seen = HashSet::new();
    let mut next = vec![(counter.write.0, counter.write.1 + 1)];
    while let Some((at, from)) = next.pop() {
        let met = (from..)
            .zip(&blocks[at].events[from..])
            .find_map(|(index, event)| match event {
                Event::Read(slot) if *slot == counter.slot => Some((at, index) == counter.read),
                Event::Write { slot, .. } if *slot == counter.slot => Some(true),
                _ => None,
            });
        match met {
            Some(false) => return false,
            Some(true) => {}
            None => next.extend(
                blocks[at]
                    .next
                    .iter()
                    .filter(|after| seen.insert(**after))
                    .map(|after| (*after, 0)),
            ),
        }
    }
    true
}

// --- Building it --------------------------------------------------------------

/// A construct that code can leave early, or be thrown out of.
#[derive(Debug)]
enum Scope {
    Loop {
        label: Option<String>,
        on_break: usize,
        on_continue: usize,
    },
    Labeled {
        label: String,
        on_break: usize,
    },
    Switch {
        on_break: usize,
    },
    SwitchExpr {
        on_yield: usize,
    },
    /// A `try` with the `catch` clauses at these blocks.
    Catches(Vec<usize>),
    Finally {
        entry: usize,
        /// Where code that left the `try` early goes after the `finally`:
        /// a block, and how many scopes are around it.
        leads_to: Vec<(usize, usize)>,
        rethrows: bool,
    },
}

/// What code that runs later, in a lambda or another class, uses of the
/// code around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Captured {
    Variable(usize),
    /// All fields of a class.
    Fields(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitKind {
    /// The initializers for objects of a class, with its constructors.
    Construction,
    /// The static initializers of a class.
    ClassInitialization,
    Method,
    Lambda,
}

/// Code that is one graph.
#[derive(Debug)]
struct Unit {
    kind: UnitKind,
    class: usize,
    blocks: Vec<Block>,
    current: usize,
    /// The block that all ways out lead to.
    exit: usize,
    scopes: Vec<Scope>,
    /// How many of the scopes a call may be thrown to.
    handlers: usize,
    counters: Vec<Counter>,
    /// The variables of this code by number, after the fields of the class.
    locals: Vec<usize>,
    numbers: HashMap<usize, usize>,
    captured: HashSet<Captured>,
}

/// An update of a local variable after each turn of a `for` loop, as the
/// `n++` of `for (; items.hasNext(); n++)`.
#[derive(Debug, Clone, Copy)]
struct Counter {
    assignment: usize,
    slot: usize,
    /// Where its events are: a block, and an index in it.
    read: (usize, usize),
    write: (usize, usize),
}

#[derive(Debug)]
struct Class {
    name: String,
    fields: Vec<usize>,
    by_name: HashMap<String, usize>,
    /// The methods it declares, and whether all of that name are static.
    methods: HashMap<String, bool>,
    /// What its code uses of the code around the class.
    captured: HashSet<Captured>,
}

#[derive(Default)]
struct Builder {
    flow: Flow,
    classes: Vec<Class>,
    /// The classes around the current code, innermost last.
    around: Vec<usize>,
    units: Vec<Unit>,
    /// What each name means here: the last of its variables.
    names: HashMap<String, Vec<usize>>,
    /// The names in scope, in the order they were declared.
    declared: Vec<String>,
    /// The label of the statement that comes next.
    label: Option<String>,
    /// How many `finally` clauses around this code are gone through twice.
    copies: usize,
    /// The assignments of those.
    copied: HashMap<SyntaxNode, usize>,
}

/// How many `finally` clauses, one in the other, to go through twice.
const MAX_COPIES: usize = 3;

/// Whether code has no code in it that runs apart from it.
fn is_plain(code: &SyntaxNode) -> bool {
    !code
        .descendants()
        .any(|node| matches!(node.kind(), CLASS_BODY | LAMBDA_EXPR))
}

/// The initial value written in a declarator or resource.
pub(crate) fn initializer(declaration: &SyntaxNode) -> Option<SyntaxNode> {
    let after = ast::name(declaration)?.text_range().end();
    declaration
        .children()
        .filter(|child| child.kind() != ANNOTATION && child.text_range().start() >= after)
        .last()
}

/// Whether a constructor starts by calling another: `this(...)`.
fn delegates(constructor: &SyntaxNode) -> bool {
    ast::body(constructor)
        .and_then(|body| body.children().next())
        .and_then(|statement| child_node(&statement, METHOD_CALL))
        .and_then(|call| call.children().next())
        .is_some_and(|callee| callee.kind() == THIS_EXPR && is_constructor_call(&callee))
}

/// Whether `this` or `super` is what a constructor call calls.
fn is_constructor_call(callee: &SyntaxNode) -> bool {
    callee
        .parent()
        .is_some_and(|call| call.kind() == METHOD_CALL && ast::call(&call).is_none())
}

impl Builder {
    // --- Names ---

    fn declare(&mut self, node: &SyntaxNode, kind: Kind) -> usize {
        let variable = self.flow.variables.len();
        self.flow.variables.push(Variable {
            node: node.clone(),
            kind,
            is_static: false,
            class: usize::MAX,
            top: usize::MAX,
            is_read: false,
            is_captured: false,
            is_read_first: false,
            is_written_later: false,
            is_assigned_twice: false,
            is_assigned: Assigned::Never,
        });
        self.bring_in(ast::name_text(node), variable);
        if kind != Kind::Field
            && let Some(unit) = self.units.last_mut()
        {
            let number = self.classes[unit.class].fields.len() + unit.locals.len();
            unit.locals.push(variable);
            unit.numbers.insert(variable, number);
        }
        variable
    }

    fn bring_in(&mut self, name: String, variable: usize) {
        self.names.entry(name.clone()).or_default().push(variable);
        self.declared.push(name);
    }

    /// Ends the scope of the names declared since there were `count`.
    fn forget(&mut self, count: usize) {
        for name in self.declared.drain(count..) {
            if let Some(variables) = self.names.get_mut(&name) {
                variables.pop();
            }
        }
    }

    fn named(&self, name: &str) -> Option<usize> {
        self.names.get(name)?.last().copied()
    }

    // --- Classes ---

    /// Goes through a type declaration, or an anonymous class or enum
    /// constant with a body.
    fn class(&mut self, node: &SyntaxNode) {
        let Some(body) = child_node(node, CLASS_BODY) else {
            return;
        };
        let names = self.declared.len();
        let id = self.enter_class(node, &body);
        let members: Vec<_> = body.children().collect();
        self.initialization(id, &members, true);
        self.initialization(id, &members, false);
        for member in &members {
            match member.kind() {
                METHOD_DECL => self.method(id, member),
                CONSTRUCTOR_DECL if delegates(member) => self.method(id, member),
                kind if kind.is_type_decl() => self.class(member),
                _ => {}
            }
        }
        self.around.pop();
        self.forget(names);
        let mut captured = std::mem::take(&mut self.classes[id].captured);
        captured.retain(|what| match what {
            Captured::Variable(variable) => self.flow.variables[*variable].class != id,
            Captured::Fields(class) => *class != id,
        });
        self.use_captured(captured);
    }

    fn enter_class(&mut self, node: &SyntaxNode, body: &SyntaxNode) -> usize {
        let id = self.classes.len();
        let mut class = Class {
            name: if node.kind().is_type_decl() {
                ast::name_text(node)
            } else {
                String::new()
            },
            fields: Vec::new(),
            by_name: HashMap::new(),
            methods: HashMap::new(),
            captured: HashSet::new(),
        };
        if let Some(superclass) = classes::superclass(node) {
            let superclass = classes::simple_name(&superclass).to_string();
            self.flow
                .superclasses
                .entry(class.name.clone())
                .or_insert(superclass);
        }
        let mut fields = Vec::new();
        if node.kind() == RECORD_DECL {
            fields.extend(
                ast::params(node)
                    .into_iter()
                    .map(|component| (component, false)),
            );
        }
        let all_static = ast::is_interface(node);
        for member in body.children() {
            let is_static = all_static || ast::has_modifier(&member, STATIC_KW);
            match member.kind() {
                FIELD_DECL => fields.extend(
                    member
                        .children()
                        .filter(|child| child.kind() == VARIABLE_DECLARATOR)
                        .map(|declarator| (declarator, is_static)),
                ),
                METHOD_DECL => {
                    let only_static = class.methods.entry(ast::name_text(&member)).or_insert(true);
                    *only_static &= ast::has_modifier(&member, STATIC_KW);
                }
                _ => {}
            }
        }
        for (field, is_static) in fields {
            let kind = if field.kind() == PARAM {
                Kind::Given
            } else {
                Kind::Field
            };
            let name = ast::name_text(&field);
            // Not `declare`, which would make a component a local variable
            // of the code around the record.
            let variable = self.flow.variables.len();
            self.flow.variables.push(Variable {
                node: field,
                kind,
                is_static,
                class: id,
                top: self.around.first().copied().unwrap_or(id),
                is_read: false,
                is_captured: false,
                is_read_first: false,
                is_written_later: false,
                is_assigned_twice: false,
                is_assigned: Assigned::Never,
            });
            self.bring_in(name.clone(), variable);
            class.fields.push(variable);
            class.by_name.insert(name, variable);
        }
        self.classes.push(class);
        self.around.push(id);
        id
    }

    /// The initializers of a class in order; and for those of an object,
    /// the constructors after them.
    fn initialization(&mut self, class: usize, members: &[SyntaxNode], of_class: bool) {
        self.enter_unit(
            class,
            if of_class {
                UnitKind::ClassInitialization
            } else {
                UnitKind::Construction
            },
        );
        for member in members {
            match member.kind() {
                ENUM_CONSTANT if of_class => {
                    for child in member.children() {
                        match child.kind() {
                            ARG_LIST => self.children(&child),
                            CLASS_BODY => self.class(member),
                            _ => {}
                        }
                    }
                }
                FIELD_DECL => {
                    for field in member.children() {
                        let Some(&variable) =
                            self.classes[class].by_name.get(&ast::name_text(&field))
                        else {
                            continue;
                        };
                        if field.kind() == VARIABLE_DECLARATOR
                            && self.flow.variables[variable].is_static == of_class
                            && self.flow.variables[variable].node == field
                        {
                            self.initial_value(&field, variable);
                        }
                    }
                }
                INITIALIZER_BLOCK if ast::has_modifier(member, STATIC_KW) == of_class => {
                    self.children(member);
                }
                _ => {}
            }
        }
        let constructors: Vec<_> = members
            .iter()
            .filter(|member| member.kind() == CONSTRUCTOR_DECL && !delegates(member))
            .collect();
        let unit = self.unit();
        let (initialized, exit) = (unit.current, unit.exit);
        // As in PMD, a constructor that leaves the work to another with
        // `this(...)` is seen as one that assigns no field.
        let some_delegate = !of_class && members.iter().any(delegates);
        if of_class || constructors.is_empty() || some_delegate {
            self.edge(initialized, exit);
        }
        if !of_class {
            for constructor in constructors {
                let start = self.block_after(&[initialized]);
                self.go_on(start);
                self.callable(constructor);
                let end = self.unit().current;
                self.edge(end, exit);
            }
        }
        self.leave_unit();
    }

    fn method(&mut self, class: usize, method: &SyntaxNode) {
        self.enter_unit(class, UnitKind::Method);
        self.callable(method);
        let (end, exit) = (self.unit().current, self.unit().exit);
        self.edge(end, exit);
        self.leave_unit();
    }

    /// The parameters and body of a method or constructor.
    fn callable(&mut self, node: &SyntaxNode) {
        let Some(body) = ast::body(node) else {
            return;
        };
        let names = self.declared.len();
        let mut params = ast::params(node);
        // The compact constructor of a record: its parameters are the
        // components, which take their final values when it ends.
        let is_compact = node.kind() == CONSTRUCTOR_DECL && child_node(node, PARAM_LIST).is_none();
        if is_compact {
            params = ast::owner(node).map_or_else(Vec::new, |record| ast::params(&record));
        }
        let mut variables = Vec::new();
        for param in params {
            let variable = self.declare(&param, Kind::Parameter);
            self.assign(variable, &param, true);
            variables.push(variable);
        }
        self.statement(&body);
        if is_compact {
            for variable in variables {
                self.event_read(variable);
            }
        }
        self.forget(names);
    }

    // --- Units ---

    fn unit(&mut self) -> &mut Unit {
        self.units.last_mut().expect("code is inside a unit")
    }

    fn enter_unit(&mut self, class: usize, kind: UnitKind) {
        self.units.push(Unit {
            kind,
            class,
            blocks: vec![
                Block {
                    is_reachable: true,
                    ..Block::default()
                },
                Block::default(),
            ],
            current: 0,
            exit: 1,
            scopes: Vec::new(),
            handlers: 0,
            counters: Vec::new(),
            locals: Vec::new(),
            numbers: HashMap::new(),
            captured: HashSet::new(),
        });
    }

    /// Ends a unit: works out what becomes of the values it assigns.
    fn leave_unit(&mut self) {
        let unit = self.units.pop().expect("a unit to leave");
        self.conclude(&unit);
        if unit.kind == UnitKind::Lambda {
            self.use_captured(unit.captured);
        } else {
            self.classes[unit.class].captured.extend(unit.captured);
        }
    }

    fn conclude(&mut self, unit: &Unit) {
        let fields = self.classes[unit.class].fields.clone();
        let variables: Vec<usize> = fields.iter().chain(&unit.locals).copied().collect();
        let no_events = unit.blocks.iter().all(|block| block.events.is_empty());
        if variables.is_empty() || no_events {
            return;
        }
        let words = variables.len().div_ceil(64);
        let mut of_object = vec![0; words];
        let mut of_class = vec![0; words];
        for (number, field) in fields.iter().enumerate() {
            if self.flow.variables[*field].is_static {
                set(&mut of_class, number);
            } else {
                set(&mut of_object, number);
            }
        }
        let none = vec![0; words];
        let mut all = of_object.clone();
        add(&mut all, &of_class);

        // Which values may still be read?
        let read = |state: &mut [u64], event: Event| match event {
            Event::Read(slot) => set(state, slot),
            Event::Write { slot, .. } => unset(state, slot),
            Event::ReadFields {
                of_object: object,
                of_class: class,
            } => {
                if object {
                    add(state, &of_object);
                }
                if class {
                    add(state, &of_class);
                }
            }
        };
        let idle: HashSet<usize> = unit
            .counters
            .iter()
            .filter(|counter| counts_for_nothing(counter, &unit.blocks))
            .map(|counter| counter.assignment)
            .collect();
        self.at_writes(unit, &all, &read, |flow, assignment, _| {
            flow.assignments[assignment].is_read |= !idle.contains(&assignment);
        });
        // Which may be overwritten without having been read?
        let overwritten = |state: &mut [u64], event: Event| match event {
            // The next time around a loop, a variable declared in it is
            // another one.
            Event::Read(slot)
            | Event::Write {
                slot,
                is_initial: true,
                ..
            } => unset(state, slot),
            Event::Write { slot, .. } => set(state, slot),
            Event::ReadFields { .. } => {}
        };
        self.at_writes(unit, &none, &overwritten, |flow, assignment, _| {
            flow.assignments[assignment].is_overwritten = true;
        });
        if fields.is_empty() {
            return;
        }
        // Which fields are read before they are given a value here? What an
        // object starts with, or for a static field its class, is part of
        // the same code as what is assigned while it is initialized.
        let read_first = |state: &mut [u64], event: Event| match event {
            Event::Read(slot) => set(state, slot),
            Event::Write { slot, .. } => unset(state, slot),
            Event::ReadFields { .. } => {}
        };
        let start = self.at_start(unit, &none, &read_first);
        for (number, field) in fields.iter().enumerate() {
            let field = &mut self.flow.variables[*field];
            let is_own_start = match unit.kind {
                UnitKind::Construction => !field.is_static,
                UnitKind::ClassInitialization => field.is_static,
                UnitKind::Method | UnitKind::Lambda => false,
            };
            field.is_read_first |= !is_own_start && has(&start, number);
        }
        if unit.kind == UnitKind::Construction {
            self.conclude_construction(unit, &none, &all);
        }
    }

    /// What construction does to the fields, besides giving them an initial
    /// value.
    fn conclude_construction(&mut self, unit: &Unit, none: &Bits, all: &Bits) {
        // Which may be assigned again after this?
        let assigned = |state: &mut [u64], event: Event| {
            if let Event::Write {
                slot,
                is_initial: false,
                ..
            } = event
            {
                set(state, slot);
            }
        };
        self.at_writes(unit, none, &assigned, |flow, assignment, variable| {
            if !flow.assignments[assignment].is_initial {
                flow.variables[variable].is_assigned_twice = true;
            }
        });
        // Which may never be assigned until the end?
        let unassigned = |state: &mut [u64], event: Event| {
            if let Event::Write {
                slot,
                is_initial: false,
                ..
            } = event
            {
                unset(state, slot);
            }
        };
        let may_be_assigned = self.at_start(unit, none, &assigned);
        let may_stay = self.at_start(unit, all, &unassigned);
        let fields = self.classes[unit.class].fields.clone();
        for (number, field) in fields.into_iter().enumerate() {
            let field = &mut self.flow.variables[field];
            field.is_assigned = match (has(&may_be_assigned, number), has(&may_stay, number)) {
                (false, _) => Assigned::Never,
                (true, true) => Assigned::Sometimes,
                (true, false) => Assigned::Always,
            };
        }
    }

    /// Solves a question about a unit, and calls `found` with each
    /// assignment, and its variable, that the answer is yes for just after
    /// it.
    fn at_writes(
        &mut self,
        unit: &Unit,
        at_exit: &Bits,
        before: &impl Fn(&mut [u64], Event),
        found: impl Fn(&mut Flow, usize, usize),
    ) {
        let ends = solve(&unit.blocks, unit.exit, at_exit, before);
        for (block, mut state) in unit.blocks.iter().zip(ends) {
            for event in block.events.iter().rev() {
                if let Event::Write {
                    slot, assignment, ..
                } = *event
                    && has(&state, slot)
                {
                    let variable = self.flow.assignments[assignment].variable;
                    found(&mut self.flow, assignment, variable);
                }
                before(&mut state, *event);
            }
        }
    }

    /// Solves a question about a unit, for its start.
    fn at_start(&self, unit: &Unit, at_exit: &Bits, before: &impl Fn(&mut [u64], Event)) -> Bits {
        let mut state = solve(&unit.blocks, unit.exit, at_exit, before).swap_remove(0);
        for event in unit.blocks[0].events.iter().rev() {
            before(&mut state, *event);
        }
        state
    }

    // --- Blocks ---

    fn block(&mut self) -> usize {
        let unit = self.unit();
        unit.blocks.push(Block::default());
        unit.blocks.len() - 1
    }

    fn block_after(&mut self, before: &[usize]) -> usize {
        let block = self.block();
        for from in before {
            self.edge(*from, block);
        }
        block
    }

    fn edge(&mut self, from: usize, to: usize) {
        let blocks = &mut self.unit().blocks;
        if !blocks[from].next.contains(&to) {
            blocks[from].next.push(to);
            blocks[to].is_reachable |= blocks[from].is_reachable;
        }
    }

    fn go_on(&mut self, block: usize) {
        self.unit().current = block;
    }

    fn current(&mut self) -> usize {
        self.unit().current
    }

    /// Goes from the current block to `target`, which `around` scopes are
    /// around. What follows cannot be reached.
    fn jump(&mut self, target: usize, around: usize) {
        let from = self.current();
        self.leave(from, target, around);
        let next = self.block();
        self.go_on(next);
    }

    /// Adds the way from `from` to `target`, through the first `finally`
    /// on the way.
    fn leave(&mut self, from: usize, target: usize, around: usize) {
        for scope in self.unit().scopes[around..].iter_mut().rev() {
            if let Scope::Finally {
                entry, leads_to, ..
            } = scope
            {
                if !leads_to.contains(&(target, around)) {
                    leads_to.push((target, around));
                }
                let entry = *entry;
                self.edge(from, entry);
                return;
            }
        }
        self.edge(from, target);
    }

    /// Adds the ways an exception thrown at the end of `from` can go: to
    /// any `catch` around, as its class is not known.
    fn throw(&mut self, from: usize) {
        let mut targets = Vec::new();
        for scope in self.unit().scopes.iter_mut().rev() {
            match scope {
                Scope::Catches(clauses) => targets.extend_from_slice(clauses),
                Scope::Finally {
                    entry, rethrows, ..
                } => {
                    *rethrows = true;
                    targets.push(*entry);
                    break;
                }
                _ => {}
            }
        }
        for target in targets {
            self.edge(from, target);
        }
    }

    /// Something that may throw an exception, if there is a `try` to see it.
    fn may_throw(&mut self) {
        if self.unit().handlers == 0 {
            return;
        }
        let here = self.current();
        self.throw(here);
        let next = self.block_after(&[here]);
        self.go_on(next);
    }

    // --- Uses of variables ---

    /// The number of a variable in the current unit, if it is one of its
    /// own or a field of its class.
    fn number(&mut self, variable: usize) -> Option<usize> {
        let unit = self.units.last()?;
        if let Some(number) = unit.numbers.get(&variable) {
            return Some(*number);
        }
        if self.flow.variables[variable].class != unit.class {
            return None;
        }
        // The fields of a class are declared in a row.
        let first = self.classes[unit.class].fields.first()?;
        Some(variable - first)
    }

    fn event_read(&mut self, variable: usize) {
        match self.number(variable) {
            Some(slot) => self.event(Event::Read(slot)),
            None => self.capture(Captured::Variable(variable)),
        }
        // The code around a lambda has to know about the field too.
        if self.flow.variables[variable].class != usize::MAX {
            self.capture(Captured::Variable(variable));
        }
    }

    fn event(&mut self, event: Event) {
        let unit = self.unit();
        unit.blocks[unit.current].events.push(event);
    }

    /// Where the last event is, if it is in the current block.
    fn last_event(&mut self) -> Option<(usize, usize)> {
        let unit = self.unit();
        let last = unit.blocks[unit.current].events.len().checked_sub(1)?;
        Some((unit.current, last))
    }

    fn capture(&mut self, what: Captured) {
        if let Some(unit) = self.units.last_mut() {
            unit.captured.insert(what);
        }
    }

    /// Code that runs later uses these variables from here on.
    fn use_captured(&mut self, captured: HashSet<Captured>) {
        if self.units.is_empty() {
            return;
        }
        for what in captured {
            match what {
                Captured::Variable(variable) => self.event_read(variable),
                Captured::Fields(class) => self.read_fields(class, true, true),
            }
        }
    }

    /// A call that may read the fields of `class`.
    fn read_fields(&mut self, class: usize, of_object: bool, of_class: bool) {
        if self.unit().class == class {
            self.event(Event::ReadFields {
                of_object,
                of_class,
            });
        }
        self.capture(Captured::Fields(class));
    }

    fn read(&mut self, variable: usize) {
        self.flow.variables[variable].is_read = true;
        self.note_capture(variable, false);
        self.event_read(variable);
    }

    /// Notes a use of a field in a lambda or in a class inside its own, and
    /// a write after initialization.
    fn note_capture(&mut self, variable: usize, writes: bool) {
        let unit = self.units.last().expect("code is inside a unit");
        let (kind, class) = (unit.kind, unit.class);
        let variable = &mut self.flow.variables[variable];
        if variable.class == usize::MAX {
            return;
        }
        let is_captured = kind == UnitKind::Lambda || class != variable.class;
        variable.is_captured |= is_captured;
        variable.is_written_later |= writes && (is_captured || kind != UnitKind::Construction);
    }

    /// Returns the assignment, unless `variable` is one of the code around
    /// this.
    fn assign(&mut self, variable: usize, node: &SyntaxNode, is_initial: bool) -> Option<usize> {
        self.note_capture(variable, true);
        let slot = self.number(variable)?;
        let assignment = match self.copied.get(node) {
            Some(assignment) => *assignment,
            None => {
                self.flow.assignments.push(Assignment {
                    variable,
                    node: node.clone(),
                    is_initial,
                    is_read: false,
                    is_overwritten: false,
                });
                self.flow.assignments.len() - 1
            }
        };
        if self.copies > 0 {
            self.copied.insert(node.clone(), assignment);
        }
        self.event(Event::Write {
            slot,
            assignment,
            is_initial,
        });
        Some(assignment)
    }

    /// The initial value of a declared variable, if it has one.
    fn initial_value(&mut self, declaration: &SyntaxNode, variable: usize) {
        if let Some(value) = initializer(declaration) {
            self.expr(&value);
            self.assign(variable, declaration, true);
        }
    }

    // --- Statements ---

    /// The statements or expressions in a node, one after the other.
    fn children(&mut self, node: &SyntaxNode) {
        for child in node.children() {
            self.node(&child);
        }
    }

    fn node(&mut self, node: &SyntaxNode) {
        if is_statement(node) {
            self.statement(node);
        } else {
            self.expr(node);
        }
    }

    fn statement(&mut self, node: &SyntaxNode) {
        let label = self.label.take();
        match node.kind() {
            BLOCK => {
                let names = self.declared.len();
                self.children(node);
                self.forget(names);
            }
            LOCAL_VAR_DECL => {
                for declarator in node.children().filter(|n| n.kind() == VARIABLE_DECLARATOR) {
                    let variable = self.declare(&declarator, Kind::Local);
                    self.initial_value(&declarator, variable);
                }
            }
            kind if kind.is_type_decl() => self.class(node),
            IF_STMT => self.if_statement(node),
            WHILE_STMT | DO_STMT | FOR_STMT | FOREACH_STMT => {
                let names = self.declared.len();
                match node.kind() {
                    WHILE_STMT => self.while_statement(node, label),
                    DO_STMT => self.do_statement(node, label),
                    FOR_STMT => self.for_statement(node, label),
                    _ => self.foreach_statement(node, label),
                }
                self.forget(names);
            }
            LABELED_STMT => {
                let label = ast::name_text(node);
                let after = self.block();
                self.enter_scope(Scope::Labeled {
                    label: label.clone(),
                    on_break: after,
                });
                self.label = Some(label);
                self.children(node);
                self.label = None;
                self.leave_scope();
                self.proceed(after);
            }
            SWITCH_STMT => self.switch(node, false),
            TRY_STMT => self.try_statement(node),
            ASSERT_STMT => {
                let mut parts = node.children();
                let before = self.current();
                let after = self.block_after(&[before]);
                // Assertions are off unless asked for.
                let checked = self.block_after(&[before]);
                self.go_on(checked);
                if let Some(condition) = parts.next() {
                    let (holds, fails) = self.condition(&condition);
                    self.edge(holds, after);
                    self.go_on(fails);
                    for message in parts {
                        self.expr(&message);
                    }
                }
                self.go_on(after);
            }
            BREAK_STMT | CONTINUE_STMT | RETURN_STMT | THROW_STMT | YIELD_STMT => {
                self.leaving(node);
            }
            _ => self.children(node),
        }
    }

    /// `break`, `continue`, `return`, `throw` or `yield`.
    fn leaving(&mut self, node: &SyntaxNode) {
        if !matches!(node.kind(), BREAK_STMT | CONTINUE_STMT) {
            self.children(node);
        }
        if node.kind() == THROW_STMT {
            let here = self.current();
            self.throw(here);
            // Out of the method, the object is still there to be used; out
            // of a constructor, it is not.
            let unit = self.unit();
            if unit.kind != UnitKind::Construction && unit.handlers == 0 {
                let exit = unit.exit;
                self.edge(here, exit);
            }
            let next = self.block();
            self.go_on(next);
            return;
        }
        let wanted = ast::tokens(node)
            .find(|token| token.kind() == IDENT)
            .map(|token| token.text().to_string());
        let kind = node.kind();
        let target = self
            .unit()
            .scopes
            .iter()
            .enumerate()
            .rev()
            .find_map(|(around, scope)| {
                let target = match scope {
                    Scope::Loop { on_break, .. } if kind == BREAK_STMT && wanted.is_none() => {
                        on_break
                    }
                    Scope::Switch { on_break } if kind == BREAK_STMT && wanted.is_none() => {
                        on_break
                    }
                    Scope::Labeled { label, on_break }
                        if kind == BREAK_STMT && wanted.as_ref() == Some(label) =>
                    {
                        on_break
                    }
                    Scope::Loop {
                        label, on_continue, ..
                    } if kind == CONTINUE_STMT && (wanted.is_none() || wanted == *label) => {
                        on_continue
                    }
                    Scope::SwitchExpr { on_yield } if kind == YIELD_STMT => on_yield,
                    _ => return None,
                };
                Some((*target, around))
            });
        let (target, around) = target.unwrap_or((self.unit().exit, 0));
        self.jump(target, around);
    }

    fn enter_scope(&mut self, scope: Scope) {
        let unit = self.unit();
        unit.handlers += usize::from(matches!(scope, Scope::Catches(_) | Scope::Finally { .. }));
        unit.scopes.push(scope);
    }

    fn leave_scope(&mut self) -> Option<Scope> {
        let unit = self.unit();
        let scope = unit.scopes.pop();
        if matches!(scope, Some(Scope::Catches(_) | Scope::Finally { .. })) {
            unit.handlers -= 1;
        }
        scope
    }

    /// Goes from the current block to `next`, and on from there.
    fn proceed(&mut self, next: usize) {
        let here = self.current();
        self.edge(here, next);
        self.go_on(next);
    }

    fn if_statement(&mut self, node: &SyntaxNode) {
        let names = self.declared.len();
        let mut parts = node.children();
        let Some(condition) = parts.next() else {
            return;
        };
        let (holds, fails) = self.condition(&condition);
        self.go_on(holds);
        if let Some(then) = parts.next() {
            self.statement(&then);
        }
        let then_end = self.current();
        self.go_on(fails);
        if let Some(otherwise) = parts.next() {
            self.statement(&otherwise);
        }
        let after = self.block();
        self.proceed(after);
        // After `if (!(o instanceof String s)) return;`, `s` can be used.
        if self.unit().blocks[then_end].is_reachable {
            self.forget(names);
        }
        self.edge(then_end, after);
    }

    /// The body of a loop.
    fn loop_body(
        &mut self,
        body: Option<SyntaxNode>,
        label: Option<String>,
        on_break: usize,
        on_continue: usize,
    ) {
        self.enter_scope(Scope::Loop {
            label,
            on_break,
            on_continue,
        });
        if let Some(body) = body {
            self.statement(&body);
        }
        self.leave_scope();
        let end = self.current();
        self.edge(end, on_continue);
    }

    fn while_statement(&mut self, node: &SyntaxNode, label: Option<String>) {
        let mut parts = node.children();
        let head = self.block();
        self.proceed(head);
        let Some(condition) = parts.next() else {
            return;
        };
        let (holds, fails) = self.condition(&condition);
        let after = self.block_after(&[fails]);
        self.go_on(holds);
        self.loop_body(parts.next(), label, after, head);
        self.go_on(after);
    }

    fn do_statement(&mut self, node: &SyntaxNode, label: Option<String>) {
        let mut parts = node.children();
        let (body, condition) = (parts.next(), parts.next());
        let head = self.block();
        self.proceed(head);
        let check = self.block();
        let after = self.block();
        self.loop_body(body, label, after, check);
        self.go_on(check);
        if let Some(condition) = condition {
            let (holds, fails) = self.condition(&condition);
            self.edge(holds, head);
            self.edge(fails, after);
        }
        self.go_on(after);
    }

    fn for_statement(&mut self, node: &SyntaxNode, label: Option<String>) {
        // `init; condition; updates) body`: told apart by the semicolons
        // and the parenthesis between them.
        let (mut init, mut condition, mut updates, mut body) = (Vec::new(), None, Vec::new(), None);
        let mut part = 0;
        for element in node.children_with_tokens() {
            match element.kind() {
                SEMI | R_PAREN => part += 1,
                _ => {
                    let Some(child) = element.into_node() else {
                        continue;
                    };
                    match part {
                        0 => init.push(child),
                        1 => condition = Some(child),
                        2 => updates.push(child),
                        _ => body = Some(child),
                    }
                }
            }
        }
        for part in init {
            self.node(&part);
        }
        let head = self.block();
        self.proceed(head);
        // Without a condition, what comes after the loop cannot be
        // reached; that is of no consequence here.
        let (holds, fails) = match condition {
            Some(condition) => self.condition(&condition),
            None => (self.block_after(&[head]), head),
        };
        let after = self.block_after(&[fails]);
        let update = self.block();
        self.go_on(holds);
        self.loop_body(body, label, after, update);
        self.go_on(update);
        for part in updates {
            self.node(&part);
        }
        let end = self.current();
        self.edge(end, head);
        self.go_on(after);
    }

    fn foreach_statement(&mut self, node: &SyntaxNode, label: Option<String>) {
        let mut parts = node.children();
        let (declaration, elements, body) = (parts.next(), parts.next(), parts.next());
        if let Some(elements) = elements {
            self.expr(&elements);
        }
        let head = self.block();
        self.proceed(head);
        let after = self.block_after(&[head]);
        let start = self.block_after(&[head]);
        self.go_on(start);
        if let Some(declarator) = declaration.and_then(|d| child_node(&d, VARIABLE_DECLARATOR)) {
            let variable = self.declare(&declarator, Kind::LoopVariable);
            self.assign(variable, &declarator, true);
        }
        self.loop_body(body, label, after, head);
        self.go_on(after);
    }

    fn switch(&mut self, node: &SyntaxNode, is_expression: bool) {
        let names = self.declared.len();
        let mut parts = node.children();
        if let Some(selector) = parts.next() {
            self.expr(&selector);
        }
        let after = self.block();
        // The block that tries one case after the other.
        let mut trying = self.current();
        let mut previous: Option<usize> = None;
        self.enter_scope(if is_expression {
            Scope::SwitchExpr { on_yield: after }
        } else {
            Scope::Switch { on_break: after }
        });
        let cases = parts.next();
        for case in cases.iter().flat_map(|block| block.children()) {
            let start = self.block();
            self.go_on(trying);
            for label in case.children().filter(|n| n.kind() == CASE_LABEL) {
                self.patterns(&label);
                match child_node(&label, GUARD).and_then(|guard| guard.children().next()) {
                    Some(guard) => {
                        // It is asked only where the pattern matches.
                        let before = self.current();
                        let matching = self.block_after(&[before]);
                        self.go_on(matching);
                        let (holds, fails) = self.condition(&guard);
                        self.edge(before, fails);
                        self.edge(holds, start);
                        self.go_on(fails);
                    }
                    None => {
                        let here = self.current();
                        self.edge(here, start);
                    }
                }
            }
            trying = self.current();
            if case.kind() == SWITCH_GROUP
                && let Some(previous) = previous
            {
                self.edge(previous, start);
            }
            self.go_on(start);
            for statement in ast::statements(&case) {
                self.node(&statement);
            }
            let end = self.current();
            if case.kind() == SWITCH_RULE {
                self.edge(end, after);
            }
            previous = Some(end);
        }
        self.leave_scope();
        if let Some(previous) = previous {
            self.edge(previous, after);
        }
        // That a statement covers every value is not seen here.
        if !is_expression {
            self.edge(trying, after);
        }
        self.go_on(after);
        self.forget(names);
    }

    fn try_statement(&mut self, node: &SyntaxNode) {
        let clauses: Vec<_> = node
            .children()
            .filter(|child| child.kind() == CATCH_CLAUSE)
            .collect();
        let finally = child_node(node, FINALLY_CLAUSE);
        let finally_entry = finally.as_ref().map(|_| self.block());
        if let Some(entry) = finally_entry {
            self.enter_scope(Scope::Finally {
                entry,
                leads_to: Vec::new(),
                rethrows: false,
            });
        }
        let entries: Vec<usize> = clauses.iter().map(|_| self.block()).collect();
        self.enter_scope(Scope::Catches(entries.clone()));
        let names = self.declared.len();
        if let Some(resources) = child_node(node, RESOURCE_LIST) {
            for resource in resources.children() {
                if ast::declared_type(&resource).is_some() {
                    let variable = self.declare(&resource, Kind::Resource);
                    self.initial_value(&resource, variable);
                } else {
                    self.children(&resource);
                }
            }
        }
        if let Some(body) = ast::body(node) {
            self.statement(&body);
        }
        self.forget(names);
        self.leave_scope();
        // As if something could be thrown at the very end: closing the
        // resources may, and otherwise the last call may have, after it
        // did what it was called for.
        let mut end = self.current();
        for entry in &entries {
            self.edge(end, *entry);
        }
        let done = self.block_after(&[end]);
        for (clause, entry) in clauses.iter().zip(entries) {
            self.go_on(entry);
            if let Some(param) = child_node(clause, PARAM) {
                let variable = self.declare(&param, Kind::CaughtException);
                self.assign(variable, &param, true);
            }
            if let Some(body) = ast::body(clause) {
                self.statement(&body);
            }
            self.forget(names);
            end = self.current();
            self.edge(end, done);
        }
        self.go_on(done);
        let (Some(clause), Some(entry)) = (finally, finally_entry) else {
            return;
        };
        let (leads_to, rethrows) = match self.leave_scope() {
            Some(Scope::Finally {
                leads_to, rethrows, ..
            }) => (leads_to, rethrows),
            _ => (Vec::new(), false),
        };
        let is_left_early = rethrows || !leads_to.is_empty();
        // What runs after the `finally` depends on how the code got there,
        // so it gets two copies: one for the way through, and one for all
        // others. Copies in copies would soon be many.
        let copies = is_left_early && self.copies < MAX_COPIES && is_plain(&clause);
        if copies {
            self.copies += 1;
        } else {
            self.edge(done, entry);
        }
        self.go_on(entry);
        self.children(&clause);
        end = self.current();
        let around = self.unit().scopes.len();
        for (target, of) in leads_to {
            self.leave(end, target, of.min(around));
        }
        if rethrows {
            self.throw(end);
        }
        if copies {
            self.go_on(done);
            self.children(&clause);
            self.copies -= 1;
            end = self.current();
        }
        let after = self.block_after(&[end]);
        self.go_on(after);
    }

    // --- Expressions ---

    /// Goes through an expression whose value decides where the code goes
    /// on: the blocks for when it is true, and when it is false.
    fn condition(&mut self, node: &SyntaxNode) -> (usize, usize) {
        let node = ast::unparenthesized(node);
        match node.kind() {
            PREFIX_EXPR if ast::operator(&node) == "!" => {
                if let Some(operand) = node.children().next() {
                    let (holds, fails) = self.condition(&operand);
                    return (fails, holds);
                }
            }
            BINARY_EXPR if is_short_circuit(&node) => {
                let is_and = ast::operator(&node) == "&&";
                let decided = self.block();
                for operand in operands(&node) {
                    let (holds, fails) = self.condition(&operand);
                    let (stop, on) = if is_and {
                        (fails, holds)
                    } else {
                        (holds, fails)
                    };
                    self.edge(stop, decided);
                    self.go_on(on);
                }
                let last = self.current();
                return if is_and {
                    (last, decided)
                } else {
                    (decided, last)
                };
            }
            CONDITIONAL_EXPR => {
                let mut parts = node.children();
                if let (Some(condition), Some(first), Some(second)) =
                    (parts.next(), parts.next(), parts.next())
                {
                    let (holds, fails) = self.condition(&condition);
                    self.go_on(holds);
                    let one = self.condition(&first);
                    self.go_on(fails);
                    let other = self.condition(&second);
                    return (
                        self.block_after(&[one.0, other.0]),
                        self.block_after(&[one.1, other.1]),
                    );
                }
            }
            _ => {}
        }
        self.expr(&node);
        let here = self.current();
        (self.block_after(&[here]), self.block_after(&[here]))
    }

    /// Goes through an expression in the order it is evaluated.
    fn expr(&mut self, node: &SyntaxNode) {
        // Down the left side first, without recursion: that is where long
        // chains of operators and calls nest.
        let mut chain = vec![node.clone()];
        while let Some(left) = chain.last().and_then(|last| self.left(last)) {
            chain.push(left);
        }
        if let Some(first) = chain.pop() {
            self.simple(&first);
        }
        for node in chain.iter().rev() {
            match node.kind() {
                METHOD_CALL => {
                    self.arguments(node);
                    self.may_throw();
                }
                FIELD_ACCESS => {}
                // What is left of an operator or an array access.
                _ => {
                    for operand in node.children().skip(1) {
                        self.expr(&operand);
                    }
                }
            }
        }
    }

    /// The operand of `node` that is evaluated first and may be a chain
    /// itself.
    fn left(&mut self, node: &SyntaxNode) -> Option<SyntaxNode> {
        match node.kind() {
            BINARY_EXPR if !is_short_circuit(node) => node.children().next(),
            ARRAY_ACCESS => node.children().next(),
            METHOD_CALL => ast::receiver(node).filter(|_| ast::call(node).is_some()),
            FIELD_ACCESS => {
                if self.variable(node).is_some() {
                    return None;
                }
                let receiver = ast::receiver(node)?;
                self.outside_use(node, &receiver, false);
                Some(receiver)
            }
            _ => None,
        }
    }

    fn arguments(&mut self, node: &SyntaxNode) {
        if let Some(list) = child_node(node, ARG_LIST) {
            self.children(&list);
        }
    }

    fn simple(&mut self, node: &SyntaxNode) {
        match node.kind() {
            NAME_EXPR | FIELD_ACCESS => match self.variable(node) {
                Some(variable) => self.read(variable),
                None if node.kind() == NAME_EXPR => self.inherited_use(node, false),
                None => {}
            },
            // An object passed on, or the one a method is called on.
            THIS_EXPR | SUPER_EXPR if !is_constructor_call(node) => {
                let class = self.class_of_this(node);
                self.read_fields(class, true, false);
            }
            METHOD_CALL => {
                self.arguments(node);
                if let Some((name, _)) = ast::call(node) {
                    self.call_by_name(name.text());
                }
                self.may_throw();
            }
            NEW_EXPR => {
                for child in node.children() {
                    match child.kind() {
                        CLASS_BODY => {}
                        ARG_LIST => self.children(&child),
                        kind if ast::is_type(kind) || kind == TYPE_ARGS => {}
                        _ => self.expr(&child),
                    }
                }
                self.class(node);
                self.may_throw();
            }
            ASSIGN_EXPR => self.assignment(node),
            PREFIX_EXPR | POSTFIX_EXPR if matches!(ast::operator(node).as_str(), "++" | "--") => {
                self.assignment(node);
            }
            CONDITIONAL_EXPR => {
                let mut parts = node.children();
                let Some(condition) = parts.next() else {
                    return;
                };
                let (holds, fails) = self.condition(&condition);
                let after = self.block();
                for (start, value) in [holds, fails].into_iter().zip(parts) {
                    self.go_on(start);
                    self.expr(&value);
                    let end = self.current();
                    self.edge(end, after);
                }
                self.go_on(after);
            }
            BINARY_EXPR if is_short_circuit(node) => {
                let (holds, fails) = self.condition(node);
                let after = self.block_after(&[holds, fails]);
                self.go_on(after);
            }
            INSTANCEOF_EXPR => {
                if let Some(value) = node.children().next() {
                    self.expr(&value);
                }
                self.patterns(node);
            }
            SWITCH_EXPR => self.switch(node, true),
            LAMBDA_EXPR => self.lambda(node),
            kind if ast::is_type(kind) => {}
            _ => self.children(node),
        }
    }

    /// The variables that the patterns in `node` declare.
    fn patterns(&mut self, node: &SyntaxNode) {
        for child in node.children() {
            match child.kind() {
                TYPE_PATTERN => {
                    let variable = self.declare(&child, Kind::Given);
                    self.assign(variable, &child, true);
                }
                RECORD_PATTERN => self.patterns(&child),
                _ => {}
            }
        }
    }

    fn lambda(&mut self, node: &SyntaxNode) {
        let class = self.unit().class;
        let names = self.declared.len();
        self.enter_unit(class, UnitKind::Lambda);
        for child in node.children() {
            match child.kind() {
                LAMBDA_PARAMS => {
                    for param in child.children() {
                        self.given(&param);
                    }
                }
                PARAM => self.given(&child),
                _ => self.node(&child),
            }
        }
        let (end, exit) = (self.unit().current, self.unit().exit);
        self.edge(end, exit);
        self.leave_unit();
        self.forget(names);
    }

    fn given(&mut self, param: &SyntaxNode) {
        let variable = self.declare(param, Kind::Given);
        self.assign(variable, param, true);
    }

    /// `x = 1`, `x += 1`, `x++` and the like.
    fn assignment(&mut self, node: &SyntaxNode) {
        let mut parts = node.children();
        let Some(target) = parts.next().map(|target| ast::unparenthesized(&target)) else {
            return;
        };
        let updates = node.kind() != ASSIGN_EXPR || ast::operator(node) != "=";
        let variable = self.variable(&target);
        if variable.is_none() && target.kind() == NAME_EXPR {
            self.inherited_use(&target, true);
        }
        let mut read = None;
        match variable {
            Some(variable) if updates => {
                self.read_for_update(variable);
                read = self.last_event();
            }
            Some(_) => {}
            None => {
                if target.kind() == FIELD_ACCESS
                    && let Some(receiver) = ast::receiver(&target)
                {
                    self.outside_use(&target, &receiver, true);
                    self.expr(&receiver);
                } else {
                    self.expr(&target);
                }
            }
        }
        if let Some(value) = parts.next() {
            self.expr(&value);
        }
        if let Some(variable) = variable {
            let is_qualified = ast::receiver(&target)
                .is_some_and(|this| ast::unparenthesized(&this).children().next().is_some());
            self.flow.variables[variable].is_written_later |= updates || is_qualified;
            let assignment = self.assign(variable, node, false);
            let is_counter = node.kind() != PREFIX_EXPR
                && node
                    .parent()
                    .is_some_and(|parent| parent.kind() == FOR_STMT);
            if is_counter && let (Some(assignment), Some(read)) = (assignment, read) {
                self.count(variable, assignment, read);
            }
        }
    }

    /// Notes that `assignment`, just added, updates `variable` as a counter,
    /// whose old value was read at `read`.
    fn count(&mut self, variable: usize, assignment: usize, read: (usize, usize)) {
        let slot = self.unit().numbers.get(&variable).copied();
        if let (Some(slot), Some(write)) = (slot, self.last_event()) {
            self.unit().counters.push(Counter {
                assignment,
                slot,
                read,
                write,
            });
        }
    }

    fn read_for_update(&mut self, variable: usize) {
        self.note_capture(variable, false);
        self.event_read(variable);
    }

    // --- What names mean ---

    /// The variable that a name, `this.name` or `Type.name` means, if the
    /// file declares it and it can only be that of this object or class.
    fn variable(&self, node: &SyntaxNode) -> Option<usize> {
        if node.kind() == NAME_EXPR {
            return self.named(ast::name(node)?.text());
        }
        if node.kind() != FIELD_ACCESS {
            return None;
        }
        let receiver = ast::unparenthesized(&ast::receiver(node)?);
        let class = match receiver.kind() {
            THIS_EXPR => self.class_of_this(&receiver),
            NAME_EXPR => {
                let name = ast::name(&receiver)?;
                if self.named(name.text()).is_some() {
                    return None;
                }
                self.class_named(name.text())?
            }
            _ => return None,
        };
        let field = *self.classes[class].by_name.get(&member(node)?)?;
        // `Type.name` is not about the object.
        let is_static = self.flow.variables[field].is_static;
        (receiver.kind() == THIS_EXPR || is_static).then_some(field)
    }

    /// The class around this code that has the simple name `name`.
    fn class_named(&self, name: &str) -> Option<usize> {
        self.around
            .iter()
            .rev()
            .copied()
            .find(|class| self.classes[*class].name == name)
    }

    /// The class that `this` or `Outer.this` is an object of.
    fn class_of_this(&self, this: &SyntaxNode) -> usize {
        let innermost = *self.around.last().expect("code is inside a class");
        this.children()
            .next()
            .and_then(|outer| self.class_named(classes::simple_name(&ast::compact(&outer))))
            .unwrap_or(innermost)
    }

    /// A call of a method by its name alone: of the innermost class that
    /// has one, or an inherited one of any class around.
    fn call_by_name(&mut self, name: &str) {
        let around = self.around.clone();
        for class in around.iter().rev() {
            if let Some(is_static) = self.classes[*class].methods.get(name).copied() {
                self.read_fields(*class, !is_static, true);
                return;
            }
        }
        for class in around {
            self.read_fields(class, true, true);
        }
    }

    /// Notes `receiver.name`, where that is not a field of this object.
    fn outside_use(&mut self, node: &SyntaxNode, receiver: &SyntaxNode, writes: bool) {
        let Some(name) = member(node) else {
            return;
        };
        let receiver = ast::unparenthesized(receiver);
        let ty = match receiver.kind() {
            NAME_EXPR => {
                let name = ast::name_text(&receiver);
                match self.named(&name) {
                    Some(variable) => self.type_of(variable),
                    None => is_class_name(&name).then_some(name),
                }
            }
            FIELD_ACCESS => match self.variable(&receiver) {
                Some(variable) => self.type_of(variable),
                // `Outer.Inner`
                None => member(&receiver).filter(|name| is_class_name(name)),
            },
            NEW_EXPR | CAST_EXPR => ast::declared_type(&receiver).map(|ty| scope::type_text(&ty)),
            _ => None,
        };
        let class = ty.map(|ty| classes::simple_name(&ty).to_string());
        let top = self.around.first().copied().unwrap_or_default();
        let found = self.flow.outside.entry(name).or_default();
        found.insert(OutsideUse { top, class, writes });
    }

    /// Notes the use of a name that is not declared around it: maybe a field
    /// of a superclass.
    fn inherited_use(&mut self, name: &SyntaxNode, writes: bool) {
        let top = self.around.first().copied().unwrap_or_default();
        let found = self.flow.outside.entry(ast::name_text(name)).or_default();
        found.insert(OutsideUse {
            top,
            class: None,
            writes,
        });
    }

    fn type_of(&self, variable: usize) -> Option<String> {
        let node = &self.flow.variables[variable].node;
        let ty = match node.kind() {
            VARIABLE_DECLARATOR => node.parent().and_then(|decl| ast::declared_type(&decl)),
            _ => ast::declared_type(node),
        };
        ty.map(|ty| scope::type_text(&ty))
            .filter(|text| text != "var")
    }
}

/// The member a field access names.
fn member(node: &SyntaxNode) -> Option<String> {
    ast::tokens(node)
        .filter(|token| token.kind() == IDENT)
        .last()
        .map(|token| token.text().to_string())
}

/// Whether a name that is no variable of this file is written as that of a
/// class, rather than of a constant: `Type`, not `CONSTANT`.
fn is_class_name(name: &str) -> bool {
    name.starts_with(char::is_uppercase) && name.contains(char::is_lowercase)
}

fn is_short_circuit(node: &SyntaxNode) -> bool {
    matches!(ast::operator(node).as_str(), "&&" | "||")
}

/// The operands of a chain of one operator: `a`, `b` and `c` of
/// `a && b && c`.
fn operands(node: &SyntaxNode) -> Vec<SyntaxNode> {
    let operator = ast::operator(node);
    let mut found = Vec::new();
    let mut chain = Some(node.clone());
    while let Some(node) = chain.take() {
        if node.kind() == BINARY_EXPR && ast::operator(&node) == operator {
            let mut parts = node.children();
            chain = parts.next();
            found.extend(parts.next());
        } else {
            found.push(node);
        }
    }
    found.reverse();
    found
}

/// Whether `node` is a statement rather than an expression.
fn is_statement(node: &SyntaxNode) -> bool {
    let kind = node.kind();
    kind.is_type_decl()
        || matches!(
            kind,
            BLOCK
                | LOCAL_VAR_DECL
                | IF_STMT
                | WHILE_STMT
                | DO_STMT
                | FOR_STMT
                | FOREACH_STMT
                | LABELED_STMT
                | SWITCH_STMT
                | TRY_STMT
                | ASSERT_STMT
                | BREAK_STMT
                | CONTINUE_STMT
                | RETURN_STMT
                | THROW_STMT
                | YIELD_STMT
                | SYNCHRONIZED_STMT
                | EXPR_STMT
        )
}
