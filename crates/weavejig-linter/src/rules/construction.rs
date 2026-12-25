//! Rules about what runs while an object is being constructed.

use std::collections::{HashMap, HashSet};

use weavejig_syntax::{SyntaxKind, SyntaxKind::*, SyntaxNode, child_node};

use super::{exceptions, jdk_usage};
use crate::{Context, Diagnostic, Rule, RuleMeta, ast, classes, scope, usages};

// --- Overridable methods ------------------------------------------------------

/// An overriding method that the constructor of the superclass calls runs
/// before the constructor of its own class, so it sees fields that have no
/// value yet.
pub(crate) struct ConstructorCallsOverridableMethod;

static OVERRIDABLE_META: RuleMeta = RuleMeta::new(
    "constructor-calls-overridable-method",
    "constructors should not call methods that a subclass can override",
)
.pmd("errorprone", "ConstructorCallsOverridableMethod")
.opt_in();

/// The methods of `Object` that can be overridden, with how many arguments
/// they take.
const OBJECT_METHODS: [(&str, usize); 5] = [
    ("clone", 0),
    ("equals", 1),
    ("finalize", 0),
    ("hashCode", 0),
    ("toString", 0),
];

/// JDK classes that others are made to extend, with those of their methods
/// that cannot be overridden: a call of any other method of theirs is one
/// that a subclass may see before its constructor has run.
const JDK_CLASSES: [(&[&str], &[&str]); 7] = [
    (
        &["java.lang.Throwable"],
        &["addSuppressed", "getSuppressed"],
    ),
    (
        &[
            "java.lang.Thread",
            "java.util.concurrent.ForkJoinWorkerThread",
        ],
        &[
            "activeCount",
            "checkAccess",
            "currentThread",
            "dumpStack",
            "enumerate",
            "getAllStackTraces",
            "getDefaultUncaughtExceptionHandler",
            "getName",
            "getPriority",
            "getThreadGroup",
            "holdsLock",
            "interrupted",
            "isAlive",
            "isDaemon",
            "isVirtual",
            "join",
            "ofPlatform",
            "ofVirtual",
            "onSpinWait",
            "resume",
            "setDaemon",
            "setDefaultUncaughtExceptionHandler",
            "setName",
            "setPriority",
            "sleep",
            "startVirtualThread",
            "stop",
            "suspend",
            "threadId",
            "yield",
        ],
    ),
    (
        &["java.lang.ClassLoader", "java.net.URLClassLoader"],
        &[
            "defineClass",
            "findLoadedClass",
            "findSystemClass",
            "getDefinedPackage",
            "getDefinedPackages",
            "getParent",
            "getPlatformClassLoader",
            "getSystemClassLoader",
            "getSystemResource",
            "getSystemResourceAsStream",
            "getSystemResources",
            "getUnnamedModule",
            "isRegisteredAsParallelCapable",
            "newInstance",
            "registerAsParallelCapable",
            "resolveClass",
            "setSigners",
        ],
    ),
    (
        &[
            "java.awt.Canvas",
            "java.awt.Component",
            "java.awt.Container",
            "java.awt.Dialog",
            "java.awt.Frame",
            "java.awt.Panel",
            "java.awt.Window",
            "javax.swing.Box",
            "javax.swing.JButton",
            "javax.swing.JCheckBox",
            "javax.swing.JComboBox",
            "javax.swing.JComponent",
            "javax.swing.JDialog",
            "javax.swing.JEditorPane",
            "javax.swing.JFrame",
            "javax.swing.JInternalFrame",
            "javax.swing.JLabel",
            "javax.swing.JLayeredPane",
            "javax.swing.JList",
            "javax.swing.JMenu",
            "javax.swing.JMenuBar",
            "javax.swing.JMenuItem",
            "javax.swing.JPanel",
            "javax.swing.JPopupMenu",
            "javax.swing.JProgressBar",
            "javax.swing.JScrollPane",
            "javax.swing.JSplitPane",
            "javax.swing.JTabbedPane",
            "javax.swing.JTable",
            "javax.swing.JTextArea",
            "javax.swing.JTextField",
            "javax.swing.JTextPane",
            "javax.swing.JToggleButton",
            "javax.swing.JToolBar",
            "javax.swing.JTree",
            "javax.swing.JWindow",
        ],
        &[
            "createHorizontalStrut",
            "createVerticalStrut",
            "disableEvents",
            "dispatchEvent",
            "enableEvents",
            "getActionMap",
            "getClientProperty",
            "getContentType",
            "getDropLocation",
            "getDropMode",
            "getInputMap",
            "getTreeLock",
            "getWarningString",
            "isAlwaysOnTop",
            "isFocusTraversalPolicyProvider",
            "isFocusableWindow",
            "isPaintingForPrint",
            "putClientProperty",
            "setActionMap",
            "setAlwaysOnTop",
            "setContentType",
            "setDefaultLocale",
            "setDefaultLookAndFeelDecorated",
            "setDropMode",
            "setFocusTraversalPolicyProvider",
            "setInputMap",
        ],
    ),
    (&["java.text.MessageFormat"], &["format"]),
    (
        &["java.io.ObjectInputStream", "java.io.ObjectOutputStream"],
        &[
            "getObjectInputFilter",
            "readObject",
            "setObjectInputFilter",
            "writeObject",
        ],
    ),
    (
        &[
            "java.io.BufferedReader",
            "java.io.BufferedWriter",
            "java.io.ByteArrayInputStream",
            "java.io.ByteArrayOutputStream",
            "java.io.FilterInputStream",
            "java.io.FilterOutputStream",
            "java.io.InputStream",
            "java.io.OutputStream",
            "java.io.PrintStream",
            "java.io.PrintWriter",
            "java.io.Reader",
            "java.io.Writer",
            "java.lang.ThreadLocal",
            "java.util.AbstractCollection",
            "java.util.AbstractList",
            "java.util.AbstractMap",
            "java.util.AbstractQueue",
            "java.util.AbstractSet",
            "java.util.ArrayDeque",
            "java.util.ArrayList",
            "java.util.HashMap",
            "java.util.HashSet",
            "java.util.Hashtable",
            "java.util.IdentityHashMap",
            "java.util.LinkedHashMap",
            "java.util.LinkedHashSet",
            "java.util.LinkedList",
            "java.util.Properties",
            "java.util.Stack",
            "java.util.TreeMap",
            "java.util.TreeSet",
            "java.util.Vector",
            "java.util.WeakHashMap",
            "java.util.concurrent.ConcurrentHashMap",
            "java.util.concurrent.CopyOnWriteArrayList",
            "java.util.concurrent.LinkedBlockingDeque",
            "java.util.concurrent.LinkedBlockingQueue",
            "java.util.concurrent.PriorityBlockingQueue",
            "java.util.concurrent.ScheduledThreadPoolExecutor",
            "java.util.concurrent.ThreadPoolExecutor",
            "java.util.logging.ConsoleHandler",
            "java.util.logging.FileHandler",
            "java.util.logging.Formatter",
            "java.util.logging.Handler",
            "java.util.logging.LogRecord",
            "java.util.logging.SimpleFormatter",
            "java.util.logging.StreamHandler",
            "javax.swing.AbstractAction",
            "javax.swing.AbstractListModel",
            "javax.swing.DefaultListModel",
            "javax.swing.table.AbstractTableModel",
            "javax.swing.table.DefaultTableCellRenderer",
            "javax.swing.table.DefaultTableModel",
            "javax.swing.tree.DefaultMutableTreeNode",
            "javax.swing.tree.DefaultTreeCellRenderer",
        ],
        // Static methods among them.
        &["newHashMap", "newHashSet", "newKeySet", "withInitial"],
    ),
];

/// What a call on the object itself runs.
#[derive(Debug, Clone)]
enum Callee {
    /// A method a subclass can override, by name.
    Overridable(String),
    /// One it cannot, so what it calls in turn is known.
    Fixed(SyntaxNode),
}

/// Follows calls from one method of an object to another.
struct Calls<'a, 'b> {
    ctx: &'a Context<'b>,
    /// What each method calls on its own object.
    known: HashMap<SyntaxNode, Vec<Callee>>,
}

impl Calls<'_, '_> {
    /// The calls on the object itself in the body of a method or
    /// constructor of `class`. Code in a lambda or another class runs
    /// later, if at all.
    fn within(&self, body: &SyntaxNode, class: &SyntaxNode) -> Vec<(SyntaxNode, Callee)> {
        let mut found = Vec::new();
        let mut walk = body.preorder();
        while let Some(event) = walk.next() {
            let weavejig_syntax::WalkEvent::Enter(node) = event else {
                continue;
            };
            if matches!(node.kind(), LAMBDA_EXPR | CLASS_BODY) {
                walk.skip_subtree();
            } else if let Some(callee) = self.callee(&node, class) {
                found.push((node, callee));
            }
        }
        found
    }

    fn callee(&self, call: &SyntaxNode, class: &SyntaxNode) -> Option<Callee> {
        let (name, list) = ast::call(call)?;
        if let Some(receiver) = ast::receiver(call) {
            let receiver = ast::unparenthesized(&receiver);
            if receiver.kind() != THIS_EXPR || receiver.children().next().is_some() {
                return None;
            }
        }
        let args = ast::arguments(&list);
        let mut candidates = Vec::new();
        self.methods(class, name.text(), args.len(), true, 6, &mut candidates);
        candidates.retain(|method| accepts(method, &args));
        if let Some(exact) = candidates.iter().find(|method| is_exact(method, &args)) {
            candidates = vec![exact.clone()];
        }
        let Some(first) = candidates.first() else {
            let is_inherited = OBJECT_METHODS.contains(&(name.text(), args.len()))
                || self.is_of_jdk(class, name.text(), ast::receiver(call).is_some());
            return is_inherited.then(|| Callee::Overridable(name.text().to_string()));
        };
        // Overloads that differ in this: which one is called depends on
        // types the file may not show.
        let is_overridable = is_overridable(first);
        if candidates
            .iter()
            .any(|method| self::is_overridable(method) != is_overridable)
        {
            return None;
        }
        if is_overridable {
            return Some(Callee::Overridable(name.text().to_string()));
        }
        (candidates.len() == 1 && !ast::has_modifier(first, STATIC_KW))
            .then(|| Callee::Fixed(first.clone()))
    }

    /// The methods `name` that can take `count` arguments, of `class` and
    /// of the classes and interfaces of this file it inherits from.
    fn methods(
        &self,
        class: &SyntaxNode,
        name: &str,
        count: usize,
        is_own: bool,
        depth: usize,
        found: &mut Vec<SyntaxNode>,
    ) {
        for method in ast::members(class) {
            if method.kind() != METHOD_DECL
                || ast::name_text(&method) != name
                || (!is_own && ast::has_modifier(&method, PRIVATE_KW))
                || !takes(&method, count)
            {
                continue;
            }
            // One that is overridden is not called.
            let types = parameter_types(&method);
            if !found.iter().any(|other| parameter_types(other) == types) {
                found.push(method);
            }
        }
        if depth > 0 {
            for supertype in jdk_usage::supertypes(class) {
                if let Some(declared) = jdk_usage::declared_here(self.ctx, &supertype) {
                    self.methods(declared, name, count, false, depth - 1, found);
                }
            }
        }
    }

    /// Whether `name`, which no class around the call declares with these
    /// parameters, is a method of a JDK class that `class` extends, and can
    /// be overridden.
    fn is_of_jdk(&self, class: &SyntaxNode, name: &str, has_receiver: bool) -> bool {
        let Some(superclass) = classes::superclass(class) else {
            return false;
        };
        // Without `this.`, it may be a method of a class around this one, or
        // an imported one.
        let is_of_class = has_receiver || {
            let is_imported = ast::names(self.ctx.root).imports.iter().any(|import| {
                import.is_static && import.simple_name().is_none_or(|imported| imported == name)
            });
            let is_around = class.ancestors().skip(1).any(|around| {
                around.kind() == NEW_EXPR
                    || classes::superclass(&around).is_some()
                    || (around.kind().is_type_decl()
                        && ast::members(&around).iter().any(|member| {
                            member.kind() == METHOD_DECL && ast::name_text(member) == name
                        }))
            });
            !is_imported && !is_around
        };
        is_of_class
            && JDK_CLASSES.iter().any(|(names, fixed)| {
                !fixed.contains(&name)
                    && (jdk_usage::is_a(self.ctx, &superclass, &[names])
                        || (names.contains(&"java.lang.Throwable")
                            && exceptions::is_throwable(self.ctx.root, &superclass)))
            })
    }

    /// The overridable method that running `method` may call, through any
    /// number of others.
    fn leads_to(&mut self, method: &SyntaxNode, class: &SyntaxNode) -> Option<String> {
        let mut seen = HashSet::new();
        let mut next = vec![method.clone()];
        while let Some(method) = next.pop() {
            if !seen.insert(method.clone()) {
                continue;
            }
            if !self.known.contains_key(&method) {
                let calls = ast::body(&method)
                    .map(|body| self.within(&body, class))
                    .unwrap_or_default();
                let callees = calls.into_iter().map(|(_, callee)| callee).collect();
                self.known.insert(method.clone(), callees);
            }
            for callee in &self.known[&method] {
                match callee {
                    Callee::Overridable(name) => return Some(name.clone()),
                    Callee::Fixed(method) => next.push(method.clone()),
                }
            }
        }
        None
    }
}

/// Whether a method can be called with `count` arguments.
fn takes(method: &SyntaxNode, count: usize) -> bool {
    let params = ast::params(method);
    if params.last().is_some_and(is_varargs) {
        count + 1 >= params.len()
    } else {
        count == params.len()
    }
}

fn is_varargs(param: &SyntaxNode) -> bool {
    ast::tokens(param).any(|token| token.kind() == ELLIPSIS)
}

fn parameter_types(method: &SyntaxNode) -> Vec<String> {
    ast::params(method)
        .iter()
        .filter_map(ast::declared_type)
        .map(|ty| scope::type_text(&ty))
        .collect()
}

/// Whether a method may take these arguments, as far as their types can be
/// told: a string is no number, and the other way round.
fn accepts(method: &SyntaxNode, args: &[SyntaxNode]) -> bool {
    const NUMBERS: [&str; 7] = ["byte", "short", "char", "int", "long", "float", "double"];
    ast::params(method).iter().zip(args).all(|(param, arg)| {
        let (Some(wanted), Some(given)) = (
            ast::declared_type(param).map(|ty| scope::type_text(&ty)),
            scope::evident_type(arg),
        ) else {
            return true;
        };
        let is_number = |ty: &str| NUMBERS.contains(&ty);
        let is_primitive = |ty: &str| is_number(ty) || ty == "boolean";
        match (is_primitive(&wanted), is_primitive(&given)) {
            (true, true) => is_number(&wanted) == is_number(&given),
            (true, false) => given != "String",
            (false, true) => wanted != "String",
            (false, false) => (wanted == "String") <= (given == "String") || wanted == given,
        }
    })
}

/// Whether the arguments of a call have the very types of the parameters.
fn is_exact(method: &SyntaxNode, args: &[SyntaxNode]) -> bool {
    let types = parameter_types(method);
    !args.is_empty()
        && types.len() == args.len()
        && types
            .iter()
            .zip(args)
            .all(|(wanted, arg)| jdk_usage::type_of(arg).as_ref() == Some(wanted))
}

/// Whether a subclass can override a method of a class that has any.
fn is_overridable(method: &SyntaxNode) -> bool {
    ![PRIVATE_KW, STATIC_KW, FINAL_KW]
        .iter()
        .any(|kind| ast::has_modifier(method, *kind))
}

/// Whether a class can have subclasses. That of an enum is the body of a
/// constant.
fn is_extensible(class: &SyntaxNode) -> bool {
    match class.kind() {
        CLASS_DECL => !ast::has_modifier(class, FINAL_KW),
        ENUM_DECL => ast::members(class).iter().any(|member| {
            member.kind() == ENUM_CONSTANT && child_node(member, CLASS_BODY).is_some()
        }),
        _ => false,
    }
}

impl Rule for ConstructorCallsOverridableMethod {
    fn meta(&self) -> &'static RuleMeta {
        &OVERRIDABLE_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, ENUM_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !is_extensible(node) {
            return;
        }
        let mut calls = Calls {
            ctx,
            known: HashMap::new(),
        };
        for constructor in ast::members(node) {
            if constructor.kind() != CONSTRUCTOR_DECL {
                continue;
            }
            let Some(body) = ast::body(&constructor) else {
                continue;
            };
            for (call, callee) in calls.within(&body, node) {
                let message = match callee {
                    Callee::Overridable(name) => {
                        format!(
                            "a subclass can override `{name}`, which runs before its constructor"
                        )
                    }
                    Callee::Fixed(method) => {
                        let Some(name) = calls.leads_to(&method, node) else {
                            continue;
                        };
                        format!(
                            "`{}` calls `{name}`, which a subclass can override and which runs before its constructor",
                            ast::name_text(&method)
                        )
                    }
                };
                let range =
                    ast::call(&call).map_or(call.text_range(), |(name, _)| name.text_range());
                out.push(Diagnostic::new(&OVERRIDABLE_META, range, message));
            }
        }
    }
}

// --- Static fields ------------------------------------------------------------

/// A constructor that assigns a static field changes it for all objects,
/// each time another is created.
pub(crate) struct AssignmentToNonFinalStatic;

static STATIC_META: RuleMeta = RuleMeta::new(
    "assignment-to-non-final-static",
    "constructors should not assign to static fields",
)
.pmd("errorprone", "AssignmentToNonFinalStatic")
.opt_in();

/// The field of this file that `target` names, if it is one.
fn field_of_file(target: &SyntaxNode, ctx: &Context<'_>) -> Option<SyntaxNode> {
    if target.kind() == NAME_EXPR {
        let found = scope::resolve(target, &ast::name_text(target))?;
        return found.is_field.then_some(found.node);
    }
    if target.kind() != FIELD_ACCESS {
        return None;
    }
    let receiver = ast::unparenthesized(&ast::receiver(target)?);
    let last = |node: &SyntaxNode| {
        ast::tokens(node)
            .filter(|token| token.kind() == IDENT)
            .last()
            .map(|token| token.text().to_string())
    };
    let class = match receiver.kind() {
        THIS_EXPR if receiver.children().next().is_none() => ast::enclosing_type(&receiver)?,
        SUPER_EXPR if receiver.children().next().is_none() => {
            let class = ast::enclosing_type(&receiver)?;
            jdk_usage::declared_here(ctx, &classes::superclass(&class)?)?.clone()
        }
        // `Type.name`, or `Outer.Type.name`.
        NAME_EXPR if scope::resolve(&receiver, &ast::name_text(&receiver)).is_some() => {
            return None;
        }
        NAME_EXPR | FIELD_ACCESS => ctx.type_named(&last(&receiver)?)?.clone(),
        _ => return None,
    };
    Some(scope::field(&class, &last(target)?)?.node)
}

impl Rule for AssignmentToNonFinalStatic {
    fn meta(&self) -> &'static RuleMeta {
        &STATIC_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[ASSIGN_EXPR, PREFIX_EXPR, POSTFIX_EXPR]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        if !node
            .ancestors()
            .any(|around| around.kind() == CONSTRUCTOR_DECL)
        {
            return;
        }
        let Some(target) = node.children().next() else {
            return;
        };
        let target = ast::unparenthesized(&target);
        if !usages::access(&target).writes() {
            return;
        }
        let Some(field) = field_of_file(&target, ctx) else {
            return;
        };
        let is_static = field.parent().is_some_and(|declaration| {
            declaration.kind() == FIELD_DECL
                && ast::has_modifier(&declaration, STATIC_KW)
                && !ast::has_modifier(&declaration, FINAL_KW)
        });
        if is_static {
            out.push(Diagnostic::new(
                &STATIC_META,
                target.text_range(),
                format!(
                    "`{}` is static, so each new object changes it for all others",
                    ast::name_text(&field)
                ),
            ));
        }
    }
}
