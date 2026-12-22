//! The rules about the order of imports.
//!
//! Both walk the imports from the top and look at each one next to what
//! came before it: the group it is in, the lines that separate it, and
//! its place within the group. They differ in what a group is. Both mend
//! a file the same way, by writing the imports again in the order the
//! rule asks for, and only where nothing but whitespace is between them.

use std::cmp::Ordering;

use weavejig_syntax::{SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token, last_token};

use crate::options::{OptionDefault, OptionSpec};
use crate::pattern::Pattern;
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta};

/// An import, with what the rules ask of it.
struct Import {
    node: SyntaxNode,
    /// The name as written, with `.*` where everything is imported.
    name: String,
    is_static: bool,
    /// The lines between it and the import before it.
    lines: u32,
    /// How many of those are empty.
    blanks: u32,
}

/// The significant text of a name: a name may be split over lines.
fn name_text(name: &SyntaxNode) -> String {
    name.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_string())
        .collect()
}

fn imports(ctx: &Context<'_>) -> Vec<Import> {
    let mut out: Vec<Import> = Vec::new();
    let mut end = 0;
    for node in ctx
        .root
        .children()
        .filter(|node| node.kind() == IMPORT_DECL)
    {
        let Some(named) = child_node(&node, NAME) else {
            continue;
        };
        let mut name = name_text(&named);
        if child_token(&node, STAR).is_some() {
            name.push_str(".*");
        }
        let (first, last) = (ctx.first_line(&node), ctx.last_line(&node));
        let between = if out.is_empty() { 0..0 } else { end + 1..first };
        out.push(Import {
            is_static: child_token(&node, STATIC_KW).is_some(),
            name,
            lines: between.len() as u32,
            blanks: between
                .filter(|line| ctx.line_text(*line).trim().is_empty())
                .count() as u32,
            node,
        });
        end = last;
    }
    out
}

/// A problem with the import at an index.
type Problem = (usize, String);

/// The imports written again in `order`, with an empty line before each
/// one that `separated` names. It is offered only where nothing is lost:
/// each import starts its line, only whitespace is between them, and no
/// comment shares the line of the last, which would stay behind.
fn rewrite(
    ctx: &Context<'_>,
    imports: &[Import],
    order: &[usize],
    separated: &[bool],
) -> Option<Edit> {
    let (first, last) = (imports.first()?, imports.last()?);
    let whole = TextRange::new(
        first.node.text_range().start(),
        last.node.text_range().end(),
    );
    let starts_line = |import: &Import| ctx.column(import.node.text_range().start()) == 1;
    let apart = imports.windows(2).all(|pair| {
        let between = TextRange::new(
            pair[0].node.text_range().end(),
            pair[1].node.text_range().start(),
        );
        let text = &ctx.text[between];
        text.contains('\n') && text.trim().is_empty()
    });
    let commented = last_token(&last.node)
        .and_then(|end| {
            end.next_token()
                .filter(|next| next.kind() == WHITESPACE)
                .map_or_else(|| end.next_token(), |space| space.next_token())
        })
        .is_some_and(|next| {
            next.kind().is_comment() && ctx.line_of(&next) == ctx.last_line(&last.node)
        });
    if !apart || commented || !imports.iter().all(starts_line) {
        return None;
    }
    let ending = if ctx.text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut text = String::new();
    for (at, index) in order.iter().enumerate() {
        if at > 0 {
            text.push_str(ending);
            if separated[at] {
                text.push_str(ending);
            }
        }
        text.push_str(&ctx.text[imports[*index].node.text_range()]);
    }
    (text != ctx.text[whole]).then(|| Edit::replace(whole, text))
}

/// The diagnostics for `problems`, each with the fix that puts the
/// imports in `order`, where there is one.
fn report(
    meta: &'static RuleMeta,
    ctx: &Context<'_>,
    imports: &[Import],
    problems: Vec<Problem>,
    sorted: impl FnOnce() -> Option<(Vec<usize>, Vec<bool>)>,
    out: &mut Vec<Diagnostic>,
) {
    if problems.is_empty() {
        return;
    }
    let fix = sorted().and_then(|(order, separated)| rewrite(ctx, imports, &order, &separated));
    for (index, message) in problems {
        let diagnostic = Diagnostic::new(meta, imports[index].node.text_range(), message);
        out.push(match &fix {
            Some(edit) => diagnostic.with_fix("put the imports in order", vec![edit.clone()]),
            None => diagnostic,
        });
    }
}

/// The imports as they would stand in `order`: next to each other, with
/// one empty line where `separated` says so.
fn arranged<'a>(imports: &'a [Import], order: &[usize], separated: &[bool]) -> Vec<Arranged<'a>> {
    order
        .iter()
        .zip(separated)
        .map(|(index, apart)| Arranged {
            import: &imports[*index],
            lines: u32::from(*apart),
            blanks: u32::from(*apart),
        })
        .collect()
}

/// An import where it stands, or where a fix would put it.
struct Arranged<'a> {
    import: &'a Import,
    lines: u32,
    blanks: u32,
}

fn standing(imports: &[Import]) -> Vec<Arranged<'_>> {
    imports
        .iter()
        .map(|import| Arranged {
            import,
            lines: import.lines,
            blanks: import.blanks,
        })
        .collect()
}

// ---------------------------------------------------------------------
// ImportOrder
// ---------------------------------------------------------------------

/// Imports are grouped, the groups come in the configured order, and the
/// imports of a group are sorted.
pub(crate) struct ImportOrder;

static ORDER_META: RuleMeta = RuleMeta::new(
    "import-order",
    "imports should be in the configured groups, in order within each group",
)
.checkstyle("ImportOrder")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "option",
        default: OptionDefault::Str("under"),
        help: "where static imports go: `top` or `bottom` of all imports, `above` or `under` the other imports of their group, or `inflow` among them",
    },
    OptionSpec {
        name: "groups",
        default: OptionDefault::List(&[]),
        help: "the groups in order, each a package prefix, a regular expression between `/`, or `*` for the imports no other group takes",
    },
    OptionSpec {
        name: "ordered",
        default: OptionDefault::Bool(true),
        help: "whether the imports of a group must be in ASCII order",
    },
    OptionSpec {
        name: "separated",
        default: OptionDefault::Bool(false),
        help: "whether an empty line must separate the groups, and nothing else",
    },
    OptionSpec {
        name: "separated-static-groups",
        default: OptionDefault::Bool(false),
        help: "whether an empty line must separate the groups of static imports, when they are at the top or the bottom",
    },
    OptionSpec {
        name: "case-sensitive",
        default: OptionDefault::Bool(true),
        help: "whether the order tells upper case from lower case",
    },
    OptionSpec {
        name: "static-groups",
        default: OptionDefault::List(&[]),
        help: "the groups of static imports in order, when they are at the top or the bottom",
    },
    OptionSpec {
        name: "sort-static-imports-alphabetically",
        default: OptionDefault::Bool(false),
        help: "whether static imports at the top or the bottom must be in order within their group",
    },
    OptionSpec {
        name: "use-container-ordering-for-static",
        default: OptionDefault::Bool(false),
        help: "whether static imports are ordered by the class they import from first, and then by the member",
    },
]);

/// Where static imports go.
#[derive(Clone, Copy, PartialEq)]
enum Placement {
    Top,
    Above,
    Inflow,
    Under,
    Bottom,
}

/// What a group takes.
enum Matcher {
    /// The names that start with this text, which ends in a `.`.
    Prefix(String),
    Regex(Pattern),
    /// What no other group takes.
    Rest,
    /// A group that could not be read takes nothing, and keeps its place.
    Nothing,
}

fn matchers(groups: &[String]) -> Vec<Matcher> {
    groups
        .iter()
        .map(|group| {
            let group = group.trim();
            if group == "*" {
                Matcher::Rest
            } else if group.len() >= 2 && group.starts_with('/') && group.ends_with('/') {
                Pattern::new(&group[1..group.len() - 1]).map_or(Matcher::Nothing, Matcher::Regex)
            } else if group.ends_with('.') {
                Matcher::Prefix(group.to_string())
            } else {
                Matcher::Prefix(format!("{group}."))
            }
        })
        .collect()
}

/// The group that takes a name: the one that matches it earliest, and of
/// those the one that matches the most of it. A name that none takes is
/// in the `*` group, or after all of them.
fn group_of(matchers: &[Matcher], name: &str) -> usize {
    let mut best: Option<(usize, usize, usize)> = None;
    let mut rest = None;
    for (index, matcher) in matchers.iter().enumerate() {
        let found = match matcher {
            Matcher::Prefix(prefix) => name
                .starts_with(prefix.as_str())
                .then_some((0, prefix.len())),
            Matcher::Regex(pattern) => pattern.find(name).map(|range| (range.start, range.len())),
            Matcher::Rest => {
                rest = rest.or(Some(index));
                None
            }
            Matcher::Nothing => None,
        };
        if let Some((start, len)) = found
            && best.is_none_or(|(at, most, _)| start < at || start == at && len > most)
        {
            best = Some((start, len, index));
        }
    }
    best.map(|(_, _, index)| index)
        .or(rest)
        .unwrap_or(matchers.len())
}

struct Order {
    placement: Placement,
    groups: Vec<Matcher>,
    static_groups: Vec<Matcher>,
    ordered: bool,
    separated: bool,
    separated_static: bool,
    case_sensitive: bool,
    sort_static: bool,
    by_container: bool,
}

impl Order {
    fn new(ctx: &Context<'_>) -> Order {
        let options = ctx.options;
        Order {
            placement: match options.str("option").to_ascii_lowercase().as_str() {
                "top" => Placement::Top,
                "above" => Placement::Above,
                "inflow" => Placement::Inflow,
                "bottom" => Placement::Bottom,
                _ => Placement::Under,
            },
            groups: matchers(options.list("groups")),
            static_groups: matchers(options.list("static-groups")),
            ordered: options.bool("ordered"),
            separated: options.bool("separated"),
            separated_static: options.bool("separated-static-groups"),
            case_sensitive: options.bool("case-sensitive"),
            sort_static: options.bool("sort-static-imports-alphabetically"),
            by_container: options.bool("use-container-ordering-for-static"),
        }
    }

    /// Whether static imports are a section of their own.
    fn sections(&self) -> bool {
        matches!(self.placement, Placement::Top | Placement::Bottom)
    }

    /// The place of an import's group among all groups.
    fn group(&self, import: &Import) -> usize {
        match (self.placement, import.is_static) {
            (Placement::Top, true) => group_of(&self.static_groups, &import.name),
            (Placement::Top, false) => {
                self.static_groups.len() + 1 + group_of(&self.groups, &import.name)
            }
            (Placement::Bottom, true) => {
                self.groups.len() + 1 + group_of(&self.static_groups, &import.name)
            }
            _ => group_of(&self.groups, &import.name),
        }
    }

    /// Whether an empty line belongs between two imports of different
    /// groups.
    fn apart(&self, before: &Import, import: &Import) -> bool {
        if !self.sections() {
            self.separated
        } else if before.is_static && import.is_static {
            self.separated_static
        } else if before.is_static != import.is_static {
            self.separated || self.separated_static
        } else {
            self.separated
        }
    }

    fn compare_text(&self, a: &str, b: &str) -> Ordering {
        if self.case_sensitive {
            a.cmp(b)
        } else {
            a.to_lowercase().cmp(&b.to_lowercase())
        }
    }

    fn compare(&self, a: &Import, b: &Import) -> Ordering {
        if self.by_container && a.is_static && b.is_static {
            let container = |name: &str| name.rfind('.').unwrap_or(name.len());
            let (left, right) = (&a.name[..container(&a.name)], &b.name[..container(&b.name)]);
            self.compare_text(left, right)
                .then_with(|| self.compare_text(&a.name, &b.name))
        } else {
            self.compare_text(&a.name, &b.name)
        }
    }

    /// The section of a group an import is in, where static imports are
    /// above or under the others.
    fn section(&self, import: &Import) -> u8 {
        match self.placement {
            Placement::Above => u8::from(!import.is_static),
            Placement::Under => u8::from(import.is_static),
            _ => 0,
        }
    }

    /// Whether two imports of one group and one section are compared.
    fn sorts(&self, import: &Import) -> bool {
        self.ordered && (!(self.sections() && import.is_static) || self.sort_static)
    }

    fn problems(&self, imports: &[Arranged<'_>]) -> Vec<Problem> {
        let mut out = Vec::new();
        for (index, pair) in imports.windows(2).enumerate() {
            let (before, import) = (pair[0].import, pair[1].import);
            let index = index + 1;
            let name = &import.name;
            let gap = pair[1].lines > 0;
            let (last, group) = (self.group(before), self.group(import));
            const EXTRA: &str =
                "is separated from the imports before it, which only a new group should be";
            match group.cmp(&last) {
                Ordering::Greater => {
                    let apart = self.apart(before, import);
                    if apart && !gap {
                        out.push((
                            index,
                            format!("import `{name}` starts a group and should have an empty line before it"),
                        ));
                    } else if !apart && gap {
                        out.push((index, format!("import `{name}` {EXTRA}")));
                    }
                }
                Ordering::Equal => {
                    if gap {
                        out.push((index, format!("import `{name}` {EXTRA}")));
                    }
                    if !self.ordered {
                        continue;
                    }
                    match self.section(import).cmp(&self.section(before)) {
                        Ordering::Less => out.push((
                            index,
                            format!(
                                "import `{name}` should be {} the static imports of its group",
                                if self.placement == Placement::Under {
                                    "above"
                                } else {
                                    "under"
                                }
                            ),
                        )),
                        Ordering::Equal => {
                            if self.sorts(import) && self.compare(import, before) == Ordering::Less
                            {
                                out.push((
                                    index,
                                    format!("import `{name}` should be before `{}`", before.name),
                                ));
                            }
                        }
                        Ordering::Greater => {}
                    }
                }
                Ordering::Less => {
                    let message = if self.sections() && before.is_static != import.is_static {
                        format!(
                            "import `{name}` should be with the {} imports, {} the others",
                            if import.is_static { "static" } else { "other" },
                            if (self.placement == Placement::Top) == import.is_static {
                                "above"
                            } else {
                                "under"
                            }
                        )
                    } else {
                        format!(
                            "import `{name}` belongs to a group that comes before `{}`",
                            before.name
                        )
                    };
                    out.push((index, message));
                }
            }
        }
        out
    }

    /// The order the imports should be in, and which ones an empty line
    /// goes before.
    fn sorted(&self, imports: &[Import]) -> Option<(Vec<usize>, Vec<bool>)> {
        // Static and other imports are compared in two ways when they are
        // mixed, and no one order follows from that.
        if self.placement == Placement::Inflow && self.by_container {
            return None;
        }
        let mut order: Vec<usize> = (0..imports.len()).collect();
        order.sort_by(|a, b| {
            let (a, b) = (&imports[*a], &imports[*b]);
            let grouped = self.group(a).cmp(&self.group(b));
            if !self.ordered {
                return grouped;
            }
            grouped
                .then_with(|| self.section(a).cmp(&self.section(b)))
                .then_with(|| {
                    if self.sorts(a) {
                        self.compare(a, b)
                    } else {
                        Ordering::Equal
                    }
                })
        });
        let separated: Vec<bool> = (0..order.len())
            .map(|at| {
                at > 0 && {
                    let (before, import) = (&imports[order[at - 1]], &imports[order[at]]);
                    self.group(before) != self.group(import) && self.apart(before, import)
                }
            })
            .collect();
        self.problems(&arranged(imports, &order, &separated))
            .is_empty()
            .then_some((order, separated))
    }
}

impl Rule for ImportOrder {
    fn meta(&self) -> &'static RuleMeta {
        &ORDER_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports = imports(ctx);
        if imports.len() < 2 {
            return;
        }
        let order = Order::new(ctx);
        let problems = order.problems(&standing(&imports));
        report(
            &ORDER_META,
            ctx,
            &imports,
            problems,
            || order.sorted(&imports),
            out,
        );
    }
}

// ---------------------------------------------------------------------
// CustomImportOrder
// ---------------------------------------------------------------------

/// Imports are in the groups of a list of rules, in that order, with one
/// empty line between the groups.
pub(crate) struct CustomImportOrder;

static CUSTOM_META: RuleMeta = RuleMeta::new(
    "custom-import-order",
    "imports should be in the groups the rules name, in that order",
)
.checkstyle("CustomImportOrder")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "custom-import-order-rules",
        default: OptionDefault::List(&[]),
        help: "the groups in order: `static`, `same-package(n)` for the imports that share the first n parts of the file's package, `third-party-package`, `standard-java-package` and `special-imports`",
    },
    OptionSpec {
        name: "standard-package-reg-exp",
        default: OptionDefault::Regex(r"^(java|javax)\."),
        help: "what an import of the `standard-java-package` group matches",
    },
    OptionSpec {
        name: "third-party-package-reg-exp",
        default: OptionDefault::Regex(".*"),
        help: "what an import of the `third-party-package` group matches, when no other group takes it",
    },
    OptionSpec {
        name: "special-imports-reg-exp",
        default: OptionDefault::Regex("^$"),
        help: "what an import of the `special-imports` group matches",
    },
    OptionSpec {
        name: "separate-line-between-groups",
        default: OptionDefault::Bool(true),
        help: "whether one empty line must separate the groups",
    },
    OptionSpec {
        name: "sort-imports-in-group-alphabetically",
        default: OptionDefault::Bool(false),
        help: "whether the imports of a group must be in ASCII order",
    },
]);

#[derive(Clone, Copy, PartialEq)]
enum Group {
    Static,
    SamePackage(usize),
    ThirdParty,
    Standard,
    Special,
}

impl Group {
    fn name(self) -> &'static str {
        match self {
            Group::Static => "static",
            Group::SamePackage(_) => "same-package",
            Group::ThirdParty => "third-party-package",
            Group::Standard => "standard-java-package",
            Group::Special => "special-imports",
        }
    }
}

/// The rules as written in the option, or as Checkstyle writes them:
/// in upper case with `_`, and in one value with `###` between them.
fn rules(list: &[String]) -> Vec<Group> {
    list.iter()
        .flat_map(|entry| entry.split("###"))
        .filter_map(|rule| {
            let rule = rule.trim().to_ascii_lowercase().replace('_', "-");
            Some(match rule.as_str() {
                "static" => Group::Static,
                "third-party-package" => Group::ThirdParty,
                "standard-java-package" => Group::Standard,
                "special-imports" => Group::Special,
                _ => {
                    let depth = rule.strip_prefix("same-package(")?.strip_suffix(')')?;
                    Group::SamePackage(depth.trim().parse().ok().filter(|depth| *depth > 0)?)
                }
            })
        })
        .collect()
}

struct Custom<'a> {
    rules: Vec<Group>,
    package: String,
    standard: Option<&'a Pattern>,
    third_party: Option<&'a Pattern>,
    special: Option<&'a Pattern>,
    separate: bool,
    sort: bool,
}

impl<'a> Custom<'a> {
    fn new(ctx: &Context<'a>) -> Custom<'a> {
        let options = ctx.options;
        let package = child_node(ctx.root, PACKAGE_DECL)
            .and_then(|package| child_node(&package, NAME))
            .map(|name| name_text(&name))
            .unwrap_or_default();
        Custom {
            rules: rules(options.list("custom-import-order-rules")),
            package,
            standard: options.regex("standard-package-reg-exp"),
            third_party: options.regex("third-party-package-reg-exp"),
            special: options.regex("special-imports-reg-exp"),
            separate: options.bool("separate-line-between-groups"),
            sort: options.bool("sort-imports-in-group-alphabetically"),
        }
    }

    /// The rule an import is in the group of, if any. A static import is
    /// in the static group where there is one, and an import that shares
    /// the package's start is in that group. Of the two groups with an
    /// expression of their own, the one that matches the most of the name
    /// takes it, and third-party imports are what is left.
    fn group(&self, import: &Import) -> Option<usize> {
        let place = |group: Group| self.rules.iter().position(|rule| *rule == group);
        if import.is_static
            && let Some(index) = place(Group::Static)
        {
            return Some(index);
        }
        for (index, rule) in self.rules.iter().enumerate() {
            if let Group::SamePackage(depth) = rule
                && import
                    .name
                    .split('.')
                    .take(*depth)
                    .eq(self.package.split('.').take(*depth))
            {
                return Some(index);
            }
        }
        let mut best: Option<(usize, usize, usize)> = None;
        for (index, rule) in self.rules.iter().enumerate() {
            let pattern = match rule {
                Group::Standard => self.standard,
                Group::Special => self.special,
                _ => None,
            };
            if let Some(found) = pattern.and_then(|pattern| pattern.find(&import.name))
                && best.is_none_or(|(len, start, _)| {
                    found.len() > len || found.len() == len && found.start < start
                })
            {
                best = Some((found.len(), found.start, index));
            }
        }
        best.map(|(_, _, index)| index).or_else(|| {
            place(Group::ThirdParty).filter(|_| {
                self.third_party
                    .is_some_and(|pattern| pattern.is_match(&import.name))
            })
        })
    }

    fn problems(&self, imports: &[Arranged<'_>]) -> Vec<Problem> {
        let mut out = Vec::new();
        let Some(first) = imports.first() else {
            return out;
        };
        let groups: Vec<Option<usize>> = imports
            .iter()
            .map(|placed| self.group(placed.import))
            .collect();
        // The group that should follow one: the next that has an import in
        // the file, or the imports without a group.
        let next = |group: Option<usize>| {
            groups
                .iter()
                .flatten()
                .filter(|other| Some(**other) > group)
                .min()
                .copied()
        };
        let mut current = groups[0];
        let mut highest = &first.import.name;
        // The empty lines since the last import of the current group.
        let mut since = 0;
        for (index, placed) in imports.iter().enumerate().skip(1) {
            let name = &placed.import.name;
            let group = groups[index];
            since += placed.blanks;
            if group == current {
                // Imports without a group may have others among them, and
                // the empty lines around those count too.
                let blanks = if group.is_none() {
                    since
                } else {
                    placed.blanks
                };
                if blanks > 0 {
                    out.push((
                        index,
                        format!("import `{name}` is separated from the imports of its group"),
                    ));
                }
                if self.sort && name < highest {
                    out.push((
                        index,
                        format!("import `{name}` should be before `{highest}`"),
                    ));
                } else {
                    highest = name;
                }
                since = 0;
            } else if current.is_some() && group == next(current) {
                if self.separate && placed.blanks != 1 {
                    out.push((
                        index,
                        format!("import `{name}` starts a group and should have one empty line before it"),
                    ));
                }
                current = group;
                highest = name;
                since = 0;
            } else if let Some(group) = group {
                out.push((
                    index,
                    format!(
                        "import `{name}` is out of place: it belongs to the `{}` group",
                        self.rules[group].name()
                    ),
                ));
            } else {
                out.push((
                    index,
                    format!(
                        "import `{name}` is in no group and belongs after the imports that are"
                    ),
                ));
            }
        }
        out
    }

    fn sorted(&self, imports: &[Import]) -> Option<(Vec<usize>, Vec<bool>)> {
        let group = |index: usize| self.group(&imports[index]).unwrap_or(self.rules.len());
        let mut order: Vec<usize> = (0..imports.len()).collect();
        order.sort_by(|a, b| {
            group(*a).cmp(&group(*b)).then_with(|| {
                if self.sort {
                    imports[*a].name.cmp(&imports[*b].name)
                } else {
                    Ordering::Equal
                }
            })
        });
        let separated: Vec<bool> = (0..order.len())
            .map(|at| at > 0 && self.separate && group(order[at - 1]) != group(order[at]))
            .collect();
        self.problems(&arranged(imports, &order, &separated))
            .is_empty()
            .then_some((order, separated))
    }
}

impl Rule for CustomImportOrder {
    fn meta(&self) -> &'static RuleMeta {
        &CUSTOM_META
    }

    fn check_file(&self, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let imports = imports(ctx);
        if imports.len() < 2 {
            return;
        }
        let custom = Custom::new(ctx);
        let problems = custom.problems(&standing(&imports));
        report(
            &CUSTOM_META,
            ctx,
            &imports,
            problems,
            || custom.sorted(&imports),
            out,
        );
    }
}
