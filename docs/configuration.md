# Configuration

WeaveJig reads the nearest `weavejig.toml` in the current directory or above it. Every key is optional.

```toml
# Paths never checked or formatted, relative to this file, even if named on
# the command line.
exclude = ["**/generated/**"]

[format]
style = "google" # or "aosp"

[lint]
select = ["upper-ell", "need-braces"] # default: the rules that are on by default
extend-select = ["magic-number"]      # these as well
ignore = ["avoid-star-import"]        # but never these
severity = "warning"                  # of the rules that are given none: "info", "warning" or "error"
fail-on = "error"                     # `check` exits 1 only for diagnostics at least this severe

# Rules to skip where a glob matches, relative to this file.
[lint.per-file-ignores]
"**/src/test/**" = ["magic-number", "method-name"]

# Options of a rule.
[lint.rules.magic-number]
ignore-numbers = [-1, 0, 1, 2, 100]

[lint.rules.line-length]
max = 120

# A rule runs once more for each further table of its own.
[[lint.rules.regexp-singleline]]
format = '\s+$'
message = "Line has trailing spaces."

# Any rule also takes a `severity`, a `message` to report in place of its
# own, and an `id` that names this run of it wherever rules are named.
[[lint.rules.regexp-singleline]]
format = 'System\.out\.println'
severity = "error"
message = "Use the logger."
id = "no-println"

# A file a rule reads is named from where this file is.
[lint.rules.import-control]
file = "config/import-control.xml"

# Rules to skip where a regular expression is found in the file's path.
[[lint.suppressions]]
files = '[/\\]generated[/\\]'
rules = ["all"]

# Comments that switch rules off, in place of `CHECKSTYLE:OFF` and
# `CHECKSTYLE:ON`: from one comment to another, or near one comment.
[[lint.suppression-comments]]
off = 'lint:off ([\w-]+)'
on = 'lint:on ([\w-]+)'
rules = '$1'

[[lint.suppression-comments]]
near = 'NOLINT\((\S+)\)'
lines = "+1"
rules = '$1'
```

Wherever a rule is named, so can a group be: `"all"`, `"checkstyle"`, `"pmd"`, or one of PMD's categories, such as `"pmd:errorprone"` (also `bestpractices`, `codestyle`, `design`, `documentation`, `multithreading`, `performance` and `security`). PMD's groups leave out the rules that PMD itself runs for old versions of Java only, `accessor-class-generation` and `accessor-method-generation`; name them if you want them. `ignore` has the last word:

```toml
[lint]
extend-select = ["pmd:errorprone", "pmd:performance"]
ignore = ["avoid-duplicate-literals"]
```

`weavejig rules` lists the rules, marking the opt-in ones, and `weavejig rules pmd:errorprone` those of a group; `weavejig rules --output-format json` adds each rule's options with their types and defaults. Options that are patterns are regular expressions as Java writes them, so that a pattern from a Checkstyle or PMD configuration means what it meant there: `\Q...\E`, possessive quantifiers, look-around and backreferences included. A pattern that needs none of the last two is matched in linear time by [Rust's `regex` crate](https://docs.rs/regex/latest/regex/#syntax); one that does, by a backtracking engine.

Diagnostics have a severity, `warning` unless the configuration says otherwise, for all rules or for one. It is in both outputs, and `fail-on` makes it decide the exit status: with `fail-on = "error"`, warnings are reported and `check` still exits 0.

## Suppressing diagnostics

```java
long a = 1l; // weavejig-ignore: upper-ell

// weavejig-ignore: upper-ell, magic-number
long b = 250l;

@SuppressWarnings("weavejig:magic-number")
int port() {
  return 8080;
}
```

- A comment that starts with `weavejig-ignore` covers its line if it comes after code; on a line of its own, the next line. Without rule ids it covers every rule.
- `// weavejig-ignore-file: rule-id` covers the whole file.
- `@SuppressWarnings("weavejig:rule-id")` covers the declaration it is on; `"weavejig"` and `"all"` cover every rule.

Code that already suppresses Checkstyle or PMD needs no changes. For the rules that mirror their checks, WeaveJig honours `@SuppressWarnings("checkstyle:magicnumber")` and `// CHECKSTYLE:OFF` up to `// CHECKSTYLE:ON`, and `@SuppressWarnings("PMD.RuleName")`, `@SuppressWarnings("PMD")` and `// NOPMD`.
