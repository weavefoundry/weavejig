//! Behaviour of the rules about loggers that mirror PMD's, where it depends
//! on an option or on what the file's imports say.

use weavejig_linter::{RawValue, RuleSet, lint};
use weavejig_syntax::LineIndex;

/// Lints `text` with one rule and returns the 1-based lines it reports.
fn lines(rule: &str, text: &str) -> Vec<u32> {
    lines_with(rule, &[], text)
}

/// Lints `text` with one rule, after setting some of its options.
fn lines_with(rule: &str, options: &[(&str, RawValue)], text: &str) -> Vec<u32> {
    let mut rules = RuleSet::from_selection(Some(&[rule.to_string()]), &[]).unwrap();
    for (option, value) in options {
        rules.set_option(rule, option, value.clone()).unwrap();
    }
    let index = LineIndex::new(text);
    lint(text, &rules)
        .iter()
        .map(|d| {
            assert_eq!(d.rule, rule);
            index.line_col(text, d.range.start()).line
        })
        .collect()
}

fn list(items: &[&str]) -> RawValue {
    RawValue::List(items.iter().map(|item| (*item).to_string()).collect())
}

#[test]
fn levels_and_their_guards_can_be_named() {
    let text = "\
class C {
  void m(String a) {
    log.debug(\"a\" + a);
    log.audit(\"a\" + a);
    if (log.isDebugEnabled()) log.debug(\"a\" + a);
    if (log.isAuditOn()) log.audit(\"a\" + a);
    if (log.isAuditOn()) log.debug(\"a\" + a);
  }
}
";
    let rule = "guard-log-statement";
    assert_eq!(lines(rule, text), [3, 7]);
    let options = [
        ("log-levels", list(&["debug", "audit"])),
        ("guards-methods", list(&["isDebugEnabled", "isAuditOn"])),
    ];
    assert_eq!(lines_with(rule, &options, text), [3, 4, 7]);
    // One guard for every level.
    let options = [
        ("log-levels", list(&["debug", "audit"])),
        ("guards-methods", list(&["isAuditOn"])),
    ];
    assert_eq!(lines_with(rule, &options, text), [3, 4, 5]);
}

#[test]
fn the_logger_class_and_names_can_be_set() {
    let text = "\
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
class C {
  private static final Logger LOG = LoggerFactory.getLogger(C.class);
  private static final Logger logger = LoggerFactory.getLogger(C.class);
  private static final Logger other = LoggerFactory.getLogger(Other.class);
}
class D {
  private final Logger instance;
  D(Logger instance) {
    this.instance = instance;
  }
}
";
    let rule = "proper-logger";
    assert_eq!(lines(rule, text), []);
    let class = (
        "logger-class",
        RawValue::Str("org.slf4j.Logger".to_string()),
    );
    assert_eq!(
        lines_with(rule, std::slice::from_ref(&class), text),
        [5, 6, 9]
    );
    let options = [
        class,
        ("static-logger-name", RawValue::Str("logger".to_string())),
        ("logger-name", RawValue::Str("instance".to_string())),
    ];
    assert_eq!(lines_with(rule, &options, text), [4, 6]);
}

/// A nested class has a logger of its own, which PMD objects to.
#[test]
fn a_nested_class_may_log_for_itself() {
    let text = "\
import org.apache.commons.logging.Log;
class C {
  static class Nested {
    private static final Log LOG = LogFactory.getLog(Nested.class);
  }
  static class Copied {
    private static final Log LOG = LogFactory.getLog(C.class);
  }
}
";
    assert_eq!(lines("proper-logger", text), [7]);
}

/// The class of the last argument decides whether it needs a placeholder,
/// and is mostly in another file: it is only counted as an argument where
/// it cannot be an exception.
#[test]
fn an_argument_that_may_be_an_exception_needs_no_placeholder() {
    let text = "\
import org.slf4j.Logger;
class C {
  Logger log;
  void m(ApiException e, Topic topic, String name) {
    log.warn(\"failed\", e);
    log.warn(\"failed\", future.exception());
    run((result, thrown) -> log.warn(\"failed\", thrown));
    log.warn(\"failed\", topic);
    log.warn(\"failed\", name);
    log.warn(\"failed {}\", name, topic);
    log.warn(\"failed {}\", name, e);
    log.warn(\"failed {}\", name, topic, e);
    log.warn(\"failed\", list.size());
    log.warn(\"100%% of {}\", name);
  }
}
";
    assert_eq!(
        lines("invalid-log-message-format", text),
        [8, 9, 10, 12, 13]
    );
}

#[test]
fn wildcard_imports_bring_in_loggers() {
    let text = "\
import org.apache.commons.logging.*;
class C {
  Log log;
  void m() {
    try {
      f();
    } catch (IOException e) {
      log.error(e);
      log.error(\"failed\", e);
    }
  }
}
";
    assert_eq!(lines("use-correct-exception-logging", text), [8]);
    let own = text.replace("class C {", "class Log {}\nclass C {");
    assert_eq!(lines("use-correct-exception-logging", &own), []);
}
