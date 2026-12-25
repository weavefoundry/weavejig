//! The names that configuration chooses rules by: a rule's id, or the name
//! of a group of rules.

use crate::{RuleMeta, all_rules};

/// Stands for every rule.
pub const ALL_RULES: &str = "all";

/// The rules that mirror a tool. Those of PMD also go by category:
/// `pmd:errorprone`.
const CHECKSTYLE: &str = "checkstyle";
const PMD: &str = "pmd";

/// Whether `name` is the id of the rule `meta`, or of a group it is in.
pub fn selects(name: &str, meta: &RuleMeta) -> bool {
    name == meta.id || is_in_group(name, meta)
}

fn is_in_group(name: &str, meta: &RuleMeta) -> bool {
    // PMD would not run a rule for old versions of Java.
    match (name, meta.pmd.filter(|_| !meta.old_java)) {
        (ALL_RULES, _) => true,
        (CHECKSTYLE, _) => meta.checkstyle_check().is_some(),
        (PMD, pmd) => pmd.is_some(),
        (_, Some(pmd)) => {
            let category = name
                .strip_prefix(PMD)
                .and_then(|rest| rest.strip_prefix(':'));
            category == Some(pmd.category)
        }
        _ => false,
    }
}

/// Whether `name` stands for a group of rules.
pub fn is_group(name: &str) -> bool {
    all_rules()
        .iter()
        .any(|rule| is_in_group(name, rule.meta()))
}

/// Whether `name` chooses any rule.
pub fn is_selector(name: &str) -> bool {
    all_rules().iter().any(|rule| selects(name, rule.meta()))
}

/// Whether the rule mirrors the Checkstyle check or PMD rule `name`.
/// Checkstyle's checks go by their names with and without `Check`.
pub fn mirrors(name: &str, meta: &RuleMeta) -> bool {
    let check = name.strip_suffix("Check").unwrap_or(name);
    meta.checkstyle_check() == Some(check) || meta.pmd.is_some_and(|rule| rule.name == name)
}

/// What was most likely meant by `name`, which is neither the id of a rule
/// nor the name of a group.
pub fn suggestion(name: &str) -> Option<String> {
    let ids = || all_rules().iter().map(|rule| rule.meta());
    if let Some(meta) = ids().find(|meta| mirrors(name, meta)) {
        return Some(meta.id.to_string());
    }
    let kebab = name.to_ascii_lowercase().replace('_', "-");
    let categories = ids().filter_map(|meta| Some(format!("{PMD}:{}", meta.pmd?.category)));
    ids()
        .map(|meta| meta.id.to_string())
        .chain([CHECKSTYLE.to_string()])
        .chain(categories)
        .map(|known| (distance(&kebab, &known), known))
        .min()
        .filter(|(distance, known)| distance * 4 <= known.len())
        .map(|(_, known)| known)
}

/// How many letters have to be put in, taken out or replaced to get from `a`
/// to `b`.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diagonal = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.bytes().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(x != y))
                .min(above + 1)
                .min(row[j] + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups() {
        let count = |name: &str| {
            let rules = all_rules().iter().map(|rule| rule.meta());
            rules.filter(|meta| selects(name, meta)).count()
        };
        assert_eq!(count("all"), all_rules().len());
        assert_eq!(count("upper-ell"), 1);
        assert!(count("pmd:errorprone") > 10);
        assert!(count("pmd") > count("pmd:errorprone") + count("pmd:design"));
        assert!(count("checkstyle") > 100);
        assert_eq!(count("pmd:nope"), 0);
        let old = all_rules()
            .iter()
            .map(|rule| rule.meta())
            .find(|meta| meta.id == "accessor-class-generation")
            .unwrap();
        assert!(selects(old.id, old) && selects("all", old) && !selects("pmd", old));
        assert!(is_group("pmd:security") && !is_group("upper-ell"));
        assert!(is_selector("upper-ell") && !is_selector("pmd:"));
    }

    #[test]
    fn suggestions() {
        let some = |id: &str| Some(id.to_string());
        assert_eq!(suggestion("MagicNumber"), some("magic-number"));
        assert_eq!(suggestion("MagicNumberCheck"), some("magic-number"));
        assert_eq!(suggestion("GodClass"), some("god-class"));
        assert_eq!(suggestion("magic-numbr"), some("magic-number"));
        assert_eq!(suggestion("upper_ell"), some("upper-ell"));
        assert_eq!(suggestion("pmd:error-prone"), some("pmd:errorprone"));
        assert_eq!(suggestion("PMD:Design"), some("pmd:design"));
        assert_eq!(suggestion("something-else"), None);
        assert_eq!(suggestion(""), None);
    }
}
