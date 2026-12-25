//! Which rules a run uses, and with what options.

use std::path::Path;
use std::sync::Arc;

use crate::selector::{is_selector, selects, suggestion};
use crate::suppress::{CommentFilter, SuppressionNames};
use crate::{OptionError, Options, RawValue, Rule, RuleMeta, Severity, all_rules};

/// How configuration chooses rules: by id, or by the name of a group, as
/// [`selects`] knows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    /// The rules to run. `None` is the default set: every rule that is not
    /// opt-in.
    pub select: Option<Vec<String>>,
    /// Rules to run as well as those of `select`.
    pub extend_select: Vec<String>,
    /// Rules to skip, applied last.
    pub ignore: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionError {
    UnknownRule(String),
    Option(OptionError),
}

impl std::fmt::Display for SelectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SelectionError::UnknownRule(id) => {
                write!(f, "unknown lint rule `{id}`")?;
                match suggestion(id) {
                    Some(meant) => write!(f, "; did you mean `{meant}`?"),
                    None => Ok(()),
                }
            }
            SelectionError::Option(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for SelectionError {}

impl From<OptionError> for SelectionError {
    fn from(error: OptionError) -> SelectionError {
        SelectionError::Option(error)
    }
}

/// What any rule can be given, besides its own options. A rule that runs
/// several times has them for each time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// A name for this run of the rule, which the configuration can then
    /// use wherever it names rules to skip.
    pub id: Option<String>,
    /// The severity of what it reports, if not the run's.
    pub severity: Option<Severity>,
    /// What to say in place of the rule's own messages.
    pub message: Option<String>,
}

/// The names of [`Settings`], as configuration writes them. A rule's own
/// option of the same name comes first.
const SETTINGS: [&str; 3] = ["id", "severity", "message"];

impl Settings {
    /// Sets `option` if it is one of the settings and not an option of the
    /// rule's own. `None` if it is not.
    fn set(
        &mut self,
        meta: &'static RuleMeta,
        option: &str,
        value: &RawValue,
    ) -> Option<Result<(), OptionError>> {
        if !SETTINGS.contains(&option) || meta.options.iter().any(|spec| spec.name == option) {
            return None;
        }
        let name = SETTINGS.iter().find(|name| **name == option)?;
        let wrong_type = |expected: &'static str| OptionError::WrongType {
            rule: meta.id,
            option: name,
            expected,
        };
        let RawValue::Str(text) = value else {
            return Some(Err(wrong_type("a string")));
        };
        match *name {
            "id" => self.id = Some(text.clone()),
            "message" => self.message = Some(text.clone()),
            _ => match Severity::parse(text) {
                Some(severity) => self.severity = Some(severity),
                None => return Some(Err(wrong_type("`info`, `warning` or `error`"))),
            },
        }
        Some(Ok(()))
    }
}

#[derive(Clone)]
struct Entry {
    rule: &'static dyn Rule,
    options: Arc<Options>,
    settings: Arc<Settings>,
}

/// The rules enabled for a run, each with its options.
#[derive(Clone)]
pub struct RuleSet {
    rules: Vec<Entry>,
    names: SuppressionNames,
    severity: Severity,
    /// `None` for the comments that suppress without being configured.
    filters: Option<Arc<Vec<CommentFilter>>>,
    /// The directory that the files named by options are in: that of the
    /// configuration. `None` for the working directory.
    base: Option<Arc<Path>>,
}

static NO_SETTINGS: Settings = Settings {
    id: None,
    severity: None,
    message: None,
};

fn find(id: &str) -> Option<&'static dyn Rule> {
    all_rules()
        .iter()
        .copied()
        .find(|rule| rule.meta().id == id)
}

fn with_defaults(rule: &'static dyn Rule) -> Entry {
    let meta = rule.meta();
    Entry {
        rule,
        options: Arc::new(Options::defaults(meta.id, meta.options)),
        settings: Arc::new(Settings::default()),
    }
}

fn of(rules: Vec<Entry>) -> RuleSet {
    RuleSet {
        rules,
        names: SuppressionNames::default(),
        severity: Severity::default(),
        filters: None,
        base: None,
    }
}

impl std::fmt::Debug for RuleSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.iter().map(|rule| rule.meta().id))
            .finish()
    }
}

impl RuleSet {
    /// Every rule, with default options.
    pub fn all() -> RuleSet {
        of(all_rules().iter().copied().map(with_defaults).collect())
    }

    /// The rules that run when nothing is configured.
    pub fn defaults() -> RuleSet {
        of(all_rules()
            .iter()
            .copied()
            .filter(|rule| rule.meta().default)
            .map(with_defaults)
            .collect())
    }

    /// The rules a [`Selection`] chooses, with default options.
    pub fn new(selection: &Selection) -> Result<RuleSet, SelectionError> {
        let named = selection
            .select
            .iter()
            .flatten()
            .chain(&selection.extend_select)
            .chain(&selection.ignore);
        if let Some(unknown) = named.into_iter().find(|name| !is_selector(name)) {
            return Err(SelectionError::UnknownRule(unknown.clone()));
        }
        let listed =
            |names: &[String], meta: &RuleMeta| names.iter().any(|name| selects(name, meta));
        let rules = all_rules()
            .iter()
            .copied()
            .filter(|rule| {
                let meta = rule.meta();
                let selected = match &selection.select {
                    Some(select) => listed(select, meta),
                    None => meta.default,
                };
                (selected || listed(&selection.extend_select, meta))
                    && !listed(&selection.ignore, meta)
            })
            .map(with_defaults)
            .collect();
        Ok(of(rules))
    }

    /// The rules named in `select` (every default rule if `None`), without
    /// those in `ignore`.
    pub fn from_selection(
        select: Option<&[String]>,
        ignore: &[String],
    ) -> Result<RuleSet, SelectionError> {
        RuleSet::new(&Selection {
            select: select.map(<[String]>::to_vec),
            extend_select: Vec::new(),
            ignore: ignore.to_vec(),
        })
    }

    /// Sets an option of a rule. Options of rules that exist but are not
    /// enabled are checked and then ignored, so that a configuration file can
    /// keep the options of a rule it has switched off.
    pub fn set_option(
        &mut self,
        rule: &str,
        option: &str,
        value: RawValue,
    ) -> Result<(), SelectionError> {
        let Some(known) = find(rule) else {
            return Err(SelectionError::UnknownRule(rule.to_string()));
        };
        let meta = known.meta();
        let entry = self
            .rules
            .iter_mut()
            .find(|entry| entry.rule.meta().id == meta.id);
        match entry {
            Some(entry) => {
                if let Some(set) = Arc::make_mut(&mut entry.settings).set(meta, option, &value) {
                    return Ok(set?);
                }
                Arc::make_mut(&mut entry.options).set(meta.id, meta.options, option, value)?;
            }
            None => {
                if let Some(set) = Settings::default().set(meta, option, &value) {
                    return Ok(set?);
                }
                Options::defaults(meta.id, meta.options).set(
                    meta.id,
                    meta.options,
                    option,
                    value,
                )?;
            }
        }
        Ok(())
    }

    /// Runs an enabled rule once more, with options of its own: the
    /// defaults, then `options`. So one rule can check for several things,
    /// as `regexp-singleline` does with a pattern for each. A rule that is
    /// not enabled is left out, after its options are checked.
    pub fn add_instance(
        &mut self,
        rule: &str,
        options: Vec<(String, RawValue)>,
    ) -> Result<(), SelectionError> {
        let Some(known) = find(rule) else {
            return Err(SelectionError::UnknownRule(rule.to_string()));
        };
        let meta = known.meta();
        let mut values = Options::defaults(meta.id, meta.options);
        let mut settings = Settings::default();
        for (option, value) in options {
            if let Some(set) = settings.set(meta, &option, &value) {
                set?;
                continue;
            }
            values.set(meta.id, meta.options, &option, value)?;
        }
        // After the rule's other instances, so that the rules stay in order.
        if let Some(last) = self
            .rules
            .iter()
            .rposition(|entry| entry.rule.meta().id == meta.id)
        {
            self.rules.insert(
                last + 1,
                Entry {
                    rule: known,
                    options: Arc::new(values),
                    settings: Arc::new(settings),
                },
            );
        }
        Ok(())
    }

    /// This set without the rules in `ids`, each of which is the id of a
    /// rule or the `id` one run of a rule was given.
    pub fn without(&self, ids: &[String]) -> RuleSet {
        RuleSet {
            rules: self
                .rules
                .iter()
                .filter(|entry| {
                    !ids.iter().any(|id| {
                        selects(id, entry.rule.meta()) || entry.settings.id.as_ref() == Some(id)
                    })
                })
                .cloned()
                .collect(),
            names: self.names,
            severity: self.severity,
            filters: self.filters.clone(),
            base: self.base.clone(),
        }
    }

    /// Chooses which names suppress diagnostics; see [`SuppressionNames`].
    pub fn with_suppression_names(mut self, names: SuppressionNames) -> RuleSet {
        self.names = names;
        self
    }

    pub fn suppression_names(&self) -> SuppressionNames {
        self.names
    }

    /// The comments that suppress, in place of `CHECKSTYLE:OFF` and
    /// `CHECKSTYLE:ON`. None at all is a choice too.
    pub fn with_comment_filters(mut self, filters: Vec<CommentFilter>) -> RuleSet {
        self.filters = Some(Arc::new(filters));
        self
    }

    /// Where the files that options name are looked for: the directory of
    /// the configuration that names them.
    pub fn with_base_dir(mut self, base: &Path) -> RuleSet {
        self.base = Some(Arc::from(base));
        self
    }

    pub(crate) fn base_dir(&self) -> Option<&Path> {
        self.base.as_deref()
    }

    /// `None` if the comments that suppress are the built-in ones.
    pub fn comment_filters(&self) -> Option<&[CommentFilter]> {
        self.filters.as_deref().map(Vec::as_slice)
    }

    /// The severity of the rules that are not given one of their own.
    pub fn with_severity(mut self, severity: Severity) -> RuleSet {
        self.severity = severity;
        self
    }

    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// The settings of an entry, by its place in the set: see
    /// [`Diagnostic::entry`](crate::Diagnostic).
    pub fn settings(&self, entry: usize) -> &Settings {
        self.rules
            .get(entry)
            .map_or(&NO_SETTINGS, |entry| &*entry.settings)
    }

    /// The `id`s that runs of rules were given.
    pub fn ids(&self) -> impl Iterator<Item = &str> + '_ {
        self.rules
            .iter()
            .filter_map(|entry| entry.settings.id.as_deref())
    }

    pub fn iter(&self) -> impl Iterator<Item = &'static dyn Rule> + '_ {
        self.rules.iter().map(|entry| entry.rule)
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (&'static dyn Rule, &Options)> + '_ {
        self.rules.iter().map(|entry| (entry.rule, &*entry.options))
    }

    /// The metadata of an enabled rule.
    pub fn meta(&self, id: &str) -> Option<&'static RuleMeta> {
        self.iter()
            .map(|rule| rule.meta())
            .find(|meta| meta.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }
}
