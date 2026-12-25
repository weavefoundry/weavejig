//! Behaviour of the rules about uses of JDK classes that mirror PMD's, where
//! it depends on an option or is easy to get wrong.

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
    RawValue::List(items.iter().map(|item| item.to_string()).collect())
}

#[test]
fn loose_coupling_allowed_types() {
    let rule = "loose-coupling";
    let text = "\
import java.util.HashMap;
import java.util.Properties;

class C {
  HashMap<String, String> map;
  Properties properties;
}
";
    assert_eq!(lines(rule, text), [5]);
    let none = [("allowed-types", list(&[]))];
    assert_eq!(lines_with(rule, &none, text), [5, 6]);
    let hash_map = [("allowed-types", list(&["java.util.HashMap"]))];
    assert_eq!(lines_with(rule, &hash_map, text), [6]);
}

#[test]
fn internal_arrays_returned() {
    let rule = "method-returns-internal-array";
    let text = "\
class C {
  private static final int[] EMPTY = {};
  private final int[] none = {};
  private int[] values;

  int[] empty() { return EMPTY; }
  int[] none() { return none; }
  int[] values() { return values; }
  int[] copy() { return values.clone(); }
}
";
    // Only an empty constant cannot be changed through what is returned.
    assert_eq!(lines(rule, text), [7, 8]);
}

#[test]
fn accessibility_alteration() {
    let rule = "avoid-accessibility-alteration";
    let text = "\
import java.lang.reflect.AccessibleObject;
import java.lang.reflect.Field;
import java.security.PrivilegedAction;

class C {
  <T extends AccessibleObject> void m(Field f, T member, Helper helper) {
    f.setAccessible(true);
    f.setAccessible(false);
    member.setAccessible(true);
    helper.setAccessible(true);
    setAccessible(f);
    new PrivilegedAction<Void>() {
      public Void run() {
        f.setAccessible(true);
        return null;
      }
    };
  }
}
";
    assert_eq!(lines(rule, text), [7, 9]);
}

#[test]
fn standard_charsets() {
    let rule = "use-standard-charsets";
    let text = "\
import java.nio.charset.Charset;

class C {
  private static final String UTF8 = \"UTF-8\";
  private static String mutable = \"UTF-8\";

  void m(String s) throws Exception {
    Charset.forName(\"UTF-8\");
    Charset.forName(UTF8);
    Charset.forName(mutable);
    Charset.forName(\"windows-1252\");
    s.getBytes(\"US-ASCII\");
    new String(new byte[0], \"UTF-16LE\");
    s.split(\"UTF-8\");
  }
}
";
    assert_eq!(lines(rule, text), [8, 9, 12, 13]);
}

#[test]
fn constants_of_big_numbers() {
    let rule = "big-integer-instantiation";
    let text = "\
import java.math.BigDecimal;
import java.math.BigInteger;

class C {
  void m() {
    new BigInteger(\"10\");
    new BigInteger(\"3\");
    new BigDecimal(\"0.\");
    new BigDecimal(\"1.\");
    new BigDecimal(2);
  }
}
";
    assert_eq!(lines(rule, text), [6, 8, 10]);
}

#[test]
fn to_array_calls() {
    let text = "\
import java.util.List;

class C {
  void m(List<String> l) {
    l.toArray(new String[l.size()]);
    l.toArray(new String[0]);
    l.toArray(new String[count()]);
    String[] a = (String[]) l.toArray();
    Object[] b = (Object[]) l.toArray();
  }
}
";
    assert_eq!(lines("optimizable-to-array-call", text), [5]);
    assert_eq!(lines("class-cast-exception-with-to-array", text), [8]);
}

#[test]
fn thread_run_overridden() {
    let rule = "overriding-thread-run";
    let text = "\
class C {
  static class Worker extends Thread {
    @Override
    public void run() {}
  }

  static class Deeper extends Worker {
    public void run() {}
  }

  static class Task implements Runnable {
    public void run() {}
  }

  void m() {
    new Thread() {
      public void run() {}
    };
  }
}
";
    assert_eq!(lines(rule, text), [4, 8, 17]);
}

#[test]
fn vector_reported_once_per_declaration() {
    let text = "\
import java.util.Hashtable;
import java.util.Vector;

class C {
  Vector<String> v = new Vector<>();
  Hashtable<String, String> h = new Hashtable<>();
}
";
    assert_eq!(lines("replace-java-util-vector", text), [5]);
    assert_eq!(lines("replace-hashtable-with-map", text), [6, 6]);
}

#[test]
fn stopping_the_jvm_is_for_main() {
    let text = "\
import static java.lang.System.exit;
class C {
  public static void main(String... args) {
    exit(1);
    Runnable r = () -> System.exit(2);
  }

  static void other(Runtime runtime) {
    exit(1);
    runtime.halt(1);
    system.exit(1);
  }

  static int main(String args) {
    System.exit(1);
  }
}
";
    assert_eq!(lines("do-not-terminate-vm", text), [9, 10, 15]);
}

#[test]
fn methods_that_close_can_be_named() {
    let text = "\
import java.io.InputStream;
class C {
  void m(InputStream a, Unknown b, Runnable r) {
    try {
      a.read();
    } finally {
      IOUtils.shut(a);
    }
    try {
      b.read();
    } finally {
      b.close();
    }
    try {
      a.read();
    } finally {
      r = () -> a.close();
    }
    try {
      a.read();
    } finally {
      if (a != null) a.close();
    }
  }
}
";
    let rule = "use-try-with-resources";
    assert_eq!(lines(rule, text), [19]);
    let options = [(
        "close-methods",
        RawValue::List(vec!["shut".to_string(), "close".to_string()]),
    )];
    assert_eq!(lines_with(rule, &options, text), [4, 19]);
}

#[test]
fn only_what_is_known_to_be_serializable_needs_a_version() {
    let text = "\
import java.io.Serializable;
import java.util.ArrayList;
import other.Exception;
class A implements Serializable {}
class B extends A {}
class C extends Exception {}
class D extends RuntimeException {}
class E extends ArrayList<String> { static final long serialVersionUID = 1; }
@SuppressWarnings(\"serial\") class F extends ArrayList<String> {}
class G extends Unknown {}
enum H implements Serializable { ONE }
record I(int a) implements Serializable {}
";
    assert_eq!(lines("missing-serial-version-uid", text), [4, 5, 7]);
}
