//! Suppressions: the ways source code switches diagnostics off.
//!
//! - `@SuppressWarnings("weavejig:rule-id")` on a declaration covers the
//!   declaration. `"weavejig"` and `"all"` cover every rule.
//! - `// weavejig-ignore: rule-id, other-rule` after code covers its line; on
//!   a line of its own, the next line. Without rule ids it covers every rule.
//! - `// weavejig-ignore-file: rule-id` covers the whole file.
//!
//! A `weavejig-ignore` comment must start with those words; one that only
//! mentions them is an ordinary comment.
//!
//! So that code written for Checkstyle or PMD needs no changes, their own
//! spellings work too, for the rules that mirror their checks:
//!
//! - `@SuppressWarnings("checkstyle:magicnumber")` and
//!   `@SuppressWarnings("PMD.UnusedPrivateField")` (`"PMD"` for all of PMD's);
//! - `// CHECKSTYLE:OFF` up to `// CHECKSTYLE:ON`;
//! - `// NOPMD` on the offending line.
//!
//! Which comments switch rules off and on again can be configured instead:
//! see [`CommentFilter`]. The comments configured then take the place of
//! `CHECKSTYLE:OFF` and `CHECKSTYLE:ON`.

use weavejig_syntax::{
    LineIndex, SyntaxKind::*, SyntaxNode, SyntaxToken, TextRange, TextSize, child_node,
};

use crate::{CHECKSTYLE_FILE_CHECKS, Pattern, RuleMeta, all_rules, checkstyle_class_name};

/// Comments that suppress, as configuration describes them.
///
/// The pattern of what is covered may use what the comment's own pattern
/// captured: `$1` is its first group. So `CHECKSTYLE:OFF: (\w+)` with
/// `$1` switches off the checks the comment names.
#[derive(Debug, Clone)]
pub struct CommentFilter {
    pub marks: Marks,
    pub covers: Covers,
    /// If given, only the runs of rules whose `id` this pattern is found in
    /// are covered.
    pub ids: Option<String>,
    /// Whether `//` comments count.
    pub line_comments: bool,
    /// Whether `/* */` comments count.
    pub block_comments: bool,
    /// Whether the patterns are looked for in every line of the file, not
    /// in its comments only. What is found this way covers the checks that
    /// are given files and not syntax trees as well.
    pub text: bool,
}

/// How the comments of a [`CommentFilter`] work.
#[derive(Debug, Clone)]
pub enum Marks {
    /// From a comment `off` is found in to the next one `on` is found in,
    /// for the same rules.
    Pair { off: Pattern, on: Pattern },
    /// The line of the comment, and as many lines after it (`+2`) or before
    /// it (`-2`) as `lines` says.
    Near { comment: Pattern, lines: String },
}

/// What a [`CommentFilter`] covers.
#[derive(Debug, Clone)]
pub enum Covers {
    /// The rules that mirror a Checkstyle check in whose class name the
    /// pattern is found.
    Checks(String),
    /// The rules whose id is all of what the pattern matches, and the runs
    /// of rules that were given such an `id`.
    Rules(String),
}

/// A comment a [`CommentFilter`] found, with its patterns filled in.
#[derive(Debug)]
struct Tag {
    /// Where it starts to count, for a pair; unused for a near comment.
    start: TextSize,
    /// `false` for the comment that switches the rules on again.
    off: bool,
    /// The lines covered by a near comment.
    lines: Option<(u32, u32)>,
    checks: Option<Pattern>,
    rules: Option<Pattern>,
    ids: Option<Pattern>,
    /// Whether file checks are covered.
    files: bool,
}

impl Tag {
    fn covers(&self, meta: &RuleMeta, id: Option<&str>) -> bool {
        if let Some(ids) = &self.ids
            && !id.is_some_and(|id| ids.is_match(id))
        {
            return false;
        }
        if let Some(rules) = &self.rules {
            // By the rule's id, or by the one this run of it was given.
            return rules.is_match(meta.id) || id.is_some_and(|id| rules.is_match(id));
        }
        let Some(check) = meta.checkstyle_check() else {
            return false;
        };
        if !self.files && CHECKSTYLE_FILE_CHECKS.contains(&check) {
            return false;
        }
        self.checks
            .as_ref()
            .is_some_and(|checks| checks.is_match(&checkstyle_class_name(check)))
    }
}

/// `template` with `$0`, `$1`… replaced by what the comment captured.
fn filled(template: &str, groups: &[Option<String>]) -> String {
    let mut text = template.to_string();
    if !text.contains('$') {
        return text;
    }
    // The higher numbers first, so that `$1` does not take `$10`.
    for (index, group) in groups.iter().enumerate().rev() {
        text = text.replace(&format!("${index}"), group.as_deref().unwrap_or(""));
    }
    text
}

impl CommentFilter {
    /// The filter for `CHECKSTYLE:OFF` and `CHECKSTYLE:ON`, as Checkstyle's
    /// `SuppressionCommentFilter` has it without properties.
    pub fn checkstyle_default() -> CommentFilter {
        CommentFilter {
            marks: Marks::Pair {
                off: Pattern::new("CHECKSTYLE:OFF").expect("valid pattern"),
                on: Pattern::new("CHECKSTYLE:ON").expect("valid pattern"),
            },
            covers: Covers::Checks(".*".to_string()),
            ids: None,
            line_comments: true,
            block_comments: true,
            text: false,
        }
    }

    /// The tag for a piece of text that starts at `start` on `line`, if the
    /// filter's patterns are found in it.
    fn tag(&self, piece: &str, start: TextSize, line: u32) -> Option<Tag> {
        let (groups, off, lines) = match &self.marks {
            Marks::Pair { off, on } => match off.captures(piece) {
                Some(groups) => (groups, true, None),
                None => (on.captures(piece)?, false, None),
            },
            Marks::Near { comment, lines } => {
                let groups = comment.captures(piece)?;
                let lines = filled(lines, &groups);
                let by: i64 = lines.trim().trim_start_matches('+').parse().ok()?;
                let other = (i64::from(line) + by).clamp(1, i64::from(u32::MAX));
                let other = u32::try_from(other).unwrap_or(line);
                (groups, true, Some((line.min(other), line.max(other))))
            }
        };
        // A pattern that does not compile once it is filled in covers
        // nothing.
        let (checks, rules) = match &self.covers {
            Covers::Checks(checks) => (Some(Pattern::new(&filled(checks, &groups)).ok()?), None),
            Covers::Rules(rules) => (
                None,
                Some(Pattern::new(&format!("^(?:{})$", filled(rules, &groups))).ok()?),
            ),
        };
        let ids = match &self.ids {
            Some(ids) => Some(Pattern::new(&filled(ids, &groups)).ok()?),
            None => None,
        };
        Some(Tag {
            start,
            off,
            lines,
            checks,
            rules,
            ids,
            files: self.text,
        })
    }

    /// Every tag of the filter in a file, in the order of the text.
    fn tags(&self, root: &SyntaxNode, lines: &LineIndex, text: &str) -> Vec<Tag> {
        let mut tags = Vec::new();
        let size = |offset: usize| TextSize::try_from(offset).unwrap_or_default();
        if self.text {
            let mut start = 0;
            for (index, line) in text.split('\n').enumerate() {
                let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
                tags.extend(self.tag(line.trim_end_matches('\r'), size(start), number));
                start += line.len() + 1;
            }
            return tags;
        }
        let mut token = root.first_token();
        while let Some(current) = token {
            token = current.next_token();
            let start = current.text_range().start();
            match current.kind() {
                // What follows the `//`.
                LINE_COMMENT if self.line_comments => {
                    let body = current.text().get(2..).unwrap_or("");
                    let line = lines.line_col(text, start).line;
                    tags.extend(self.tag(body, start, line));
                }
                // Each line of the comment, on its own.
                BLOCK_COMMENT if self.block_comments => {
                    let first = lines.line_col(text, start).line;
                    let mut at = usize::from(start);
                    for (line, piece) in (first..).zip(current.text().split('\n')) {
                        tags.extend(self.tag(piece.trim_end_matches('\r'), size(at), line));
                        at += piece.len() + 1;
                    }
                }
                _ => {}
            }
        }
        tags
    }
}

/// Which spellings of a suppression count.
///
/// Everything is on by default. The scoring harness narrows this to the
/// spellings the reference tool itself honours, so that a suppression meant
/// for one tool does not hide a diagnostic the other reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuppressionNames {
    /// `weavejig:` names and `weavejig-ignore` comments.
    pub weavejig: bool,
    /// `checkstyle:` names and `CHECKSTYLE:OFF` comments.
    pub checkstyle: bool,
    /// `PMD.` names and `NOPMD` comments.
    pub pmd: bool,
}

impl Default for SuppressionNames {
    fn default() -> SuppressionNames {
        SuppressionNames {
            weavejig: true,
            checkstyle: true,
            pmd: true,
        }
    }
}

impl SuppressionNames {
    pub const NONE: SuppressionNames = SuppressionNames {
        weavejig: false,
        checkstyle: false,
        pmd: false,
    };
    pub const CHECKSTYLE: SuppressionNames = SuppressionNames {
        weavejig: false,
        checkstyle: true,
        pmd: false,
    };
    pub const PMD: SuppressionNames = SuppressionNames {
        weavejig: false,
        checkstyle: false,
        pmd: true,
    };
}

/// What a suppression switches off.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Scope {
    All,
    /// Every rule that mirrors a Checkstyle check.
    Checkstyle,
    /// Every rule that mirrors a PMD rule.
    Pmd,
    Rules(Vec<&'static str>),
    /// The runs of rules that a configuration gave this `id`.
    Id(String),
}

impl Scope {
    fn covers(&self, meta: &RuleMeta, id: Option<&str>) -> bool {
        match self {
            Scope::All => true,
            Scope::Checkstyle => meta.checkstyle_check().is_some(),
            Scope::Pmd => meta.pmd.is_some(),
            Scope::Rules(ids) => ids.contains(&meta.id),
            Scope::Id(wanted) => id == Some(wanted.as_str()),
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Suppressions {
    file: Vec<Scope>,
    /// By the text they cover.
    regions: Vec<(TextRange, Scope)>,
    /// By the 1-based line they cover.
    lines: Vec<(u32, Scope)>,
    /// The tags of each configured comment filter.
    filters: Vec<Vec<Tag>>,
}

impl Suppressions {
    pub(crate) fn is_empty(&self) -> bool {
        self.file.is_empty()
            && self.regions.is_empty()
            && self.lines.is_empty()
            && self.filters.is_empty()
    }

    /// Whether a diagnostic of rule `meta` that starts at `offset`, on
    /// `line`, is suppressed. `id` is the one this run of the rule was
    /// given, if any.
    pub(crate) fn covers(
        &self,
        meta: &RuleMeta,
        id: Option<&str>,
        offset: TextSize,
        line: u32,
    ) -> bool {
        self.filters.iter().any(|tags| {
            // Near comments cover their lines; of a pair, the last comment
            // before the diagnostic that is about its rule decides.
            tags.iter().any(|tag| {
                tag.lines
                    .is_some_and(|(first, last)| (first..=last).contains(&line))
                    && tag.covers(meta, id)
            }) || tags
                .iter()
                .take_while(|tag| tag.start <= offset)
                .filter(|tag| tag.lines.is_none() && tag.covers(meta, id))
                .last()
                .is_some_and(|tag| tag.off)
        }) || self.file.iter().any(|scope| scope.covers(meta, id))
            || self
                .lines
                .iter()
                .any(|(at, scope)| *at == line && scope.covers(meta, id))
            || self
                .regions
                .iter()
                .any(|(range, scope)| range.contains_inclusive(offset) && scope.covers(meta, id))
    }

    pub(crate) fn collect(
        root: &SyntaxNode,
        lines: &LineIndex,
        text: &str,
        names: SuppressionNames,
        filters: Option<&[CommentFilter]>,
    ) -> Suppressions {
        let mut found = Suppressions::default();
        for filter in filters.unwrap_or_default() {
            let tags = filter.tags(root, lines, text);
            if !tags.is_empty() {
                found.filters.push(tags);
            }
        }
        if names == SuppressionNames::NONE {
            return found;
        }
        // Configured comments take the place of the built-in pair.
        let pair = names.checkstyle && filters.is_none();
        // Skip the tree walk for the many files that suppress nothing.
        let mentions = |word: &str| text.contains(word);
        let annotations = mentions("SuppressWarnings");
        let comments = (names.weavejig && mentions("weavejig-ignore"))
            || (pair && mentions("CHECKSTYLE:OFF"))
            || (names.pmd && mentions("NOPMD"));
        if !annotations && !comments {
            return found;
        }

        // The `CHECKSTYLE:OFF` comment a region is open from.
        let mut off: Option<TextSize> = None;
        let mut token = root.first_token();
        while let Some(current) = token {
            match current.kind() {
                IDENT if annotations && current.text() == "SuppressWarnings" => {
                    found.annotation(&current, names);
                }
                LINE_COMMENT | BLOCK_COMMENT if comments => {
                    found.comment(&current, lines, text, names, pair, &mut off);
                }
                _ => {}
            }
            token = current.next_token();
        }
        if let Some(start) = off {
            let end = TextSize::try_from(text.len()).unwrap_or_default();
            found
                .regions
                .push((TextRange::new(start, end), Scope::Checkstyle));
        }
        found
    }

    /// `name` is the `SuppressWarnings` of what may be an annotation.
    fn annotation(&mut self, name: &SyntaxToken, names: SuppressionNames) {
        let Some(annotation) = name
            .parent()
            .filter(|parent| parent.kind() == NAME)
            .and_then(|parent| parent.parent())
            .filter(|parent| parent.kind() == ANNOTATION)
        else {
            return;
        };
        let Some(args) = child_node(&annotation, ANNOTATION_ARGS) else {
            return;
        };
        // The declaration, parameter or variable the annotation is on.
        let Some(target) = annotation
            .parent()
            .filter(|modifiers| modifiers.kind() == MODIFIERS)
            .and_then(|modifiers| modifiers.parent())
        else {
            return;
        };
        let mut rules = Vec::new();
        for literal in args
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind() == STRING_LITERAL)
        {
            let value = literal.text().trim_matches('"');
            match scope_of(value, names) {
                Some(Scope::Rules(ids)) => rules.extend(ids),
                Some(scope) => self.regions.push((target.text_range(), scope)),
                None => {}
            }
        }
        if !rules.is_empty() {
            self.regions
                .push((target.text_range(), Scope::Rules(rules)));
        }
    }

    fn comment(
        &mut self,
        comment: &SyntaxToken,
        lines: &LineIndex,
        text: &str,
        names: SuppressionNames,
        pair: bool,
        off: &mut Option<TextSize>,
    ) {
        let body = comment.text();
        let start = comment.text_range().start();
        if pair {
            if body.contains("CHECKSTYLE:OFF") {
                off.get_or_insert(start);
            } else if body.contains("CHECKSTYLE:ON")
                && let Some(from) = off.take()
            {
                self.regions
                    .push((TextRange::new(from, start), Scope::Checkstyle));
            }
        }
        let line = lines.line_col(text, start).line;
        if names.pmd && comment.kind() == LINE_COMMENT && body.contains("NOPMD") {
            self.lines.push((line, Scope::Pmd));
        }
        if !names.weavejig {
            return;
        }
        if let Some(rest) = after(body, "weavejig-ignore-file") {
            self.file.push(listed(rest));
        } else if let Some(rest) = after(body, "weavejig-ignore") {
            let end_line = lines.line_col(text, comment.text_range().end()).line;
            // After code, the comment is about its own line; alone on a
            // line, about the next one.
            let trails_code = text
                [usize::from(lines.line_range(text, line).start())..usize::from(start)]
                .chars()
                .any(|c| !c.is_whitespace());
            let target = if trails_code { line } else { end_line + 1 };
            self.lines.push((target, listed(rest)));
        }
    }
}

/// What follows `marker` in a comment that starts with it. A comment that
/// only mentions the marker further on, as documentation might, is not a
/// suppression.
fn after<'a>(comment: &'a str, marker: &str) -> Option<&'a str> {
    let text = comment
        .strip_prefix("//")
        .or_else(|| comment.strip_prefix("/*"))
        .unwrap_or(comment);
    let rest = text.trim_start().strip_prefix(marker)?;
    // `weavejig-ignore` must not match `weavejig-ignore-file`, nor a longer
    // word.
    if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    Some(rest)
}

/// The rules listed after a marker: `: a, b`. Nothing listed means all.
fn listed(rest: &str) -> Scope {
    let Some(list) = rest.trim_start().strip_prefix(':') else {
        return Scope::All;
    };
    let ids: Vec<&'static str> = list
        .trim_end_matches("*/")
        .split(',')
        .filter_map(|item| item.split_whitespace().next())
        .filter_map(|id| {
            all_rules()
                .iter()
                .map(|rule| rule.meta().id)
                .find(|known| *known == id)
        })
        .collect();
    Scope::Rules(ids)
}

/// What a `@SuppressWarnings` value switches off, if anything of ours.
fn scope_of(value: &str, names: SuppressionNames) -> Option<Scope> {
    if value == "all" {
        return Some(Scope::All);
    }
    let rule_where = |matches: &dyn Fn(&RuleMeta) -> bool| {
        let ids: Vec<&'static str> = all_rules()
            .iter()
            .map(|rule| rule.meta())
            .filter(|meta| matches(meta))
            .map(|meta| meta.id)
            .collect();
        (!ids.is_empty()).then_some(Scope::Rules(ids))
    };
    if names.weavejig {
        if value == "weavejig" || value == "weavejig:all" {
            return Some(Scope::All);
        }
        if let Some(id) = value.strip_prefix("weavejig:") {
            return rule_where(&|meta| meta.id == id);
        }
    }
    if names.pmd {
        if value == "PMD" {
            return Some(Scope::Pmd);
        }
        if let Some(name) = value.strip_prefix("PMD.") {
            return rule_where(&|meta| meta.pmd.is_some_and(|rule| rule.name == name));
        }
    }
    if names.checkstyle {
        // Checkstyle matches the check's name without regard to case, with
        // or without the `checkstyle:` prefix.
        let name = value.to_ascii_lowercase();
        let name = name.strip_prefix("checkstyle:").unwrap_or(&name);
        let name = name.strip_suffix("check").unwrap_or(name);
        let named = rule_where(&|meta| {
            meta.checkstyle_check()
                .is_some_and(|check| check.eq_ignore_ascii_case(name))
        });
        // What names no check may be the `id` a configuration gave one,
        // which is matched as it is written.
        return named.or_else(|| {
            let prefixed = value
                .get(.."checkstyle:".len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("checkstyle:"));
            let id = if prefixed {
                &value["checkstyle:".len()..]
            } else {
                value
            };
            (!id.is_empty()).then(|| Scope::Id(id.to_string()))
        });
    }
    None
}
