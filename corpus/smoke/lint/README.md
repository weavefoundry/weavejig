# Lint probes

Hand-written Java that breaks each lint rule, and comes close to breaking it,
in as many ways as could be thought of. The files are scored like the rest of
the smoke corpus (`cargo xtask score`), which compares what WeaveJig reports
for them with what Checkstyle and PMD report.

The six directories hold the probes of the rules that came later:

- `javadoc/` is for the rules about Javadoc comments. Many of its files are
  a class with one field per case, each under a comment that is the case.
  `Malformed.java`, `Angles.java` and `Attributes.java` are comments that
  Checkstyle cannot take apart and so reports nothing for; they check that
  WeaveJig leaves the same ones alone.
- `checks/` is for the other rules written after the first probes.
- `takeover/` is for the rules, and the corrections to older ones, that
  came from running real projects' Checkstyle and PMD configurations: each
  file is named after what it probes. Checkstyle still reports a few lines
  of `FinalLocals*.java` and `UnusedLocalsMore.java` that WeaveJig does
  not, where it loses track of a variable; they are kept as a record of
  that.
- `layout/` is for the rules about layout: whitespace, padding, where
  lines wrap, where braces go, blank lines, the order of imports, and where
  annotations, comments and text blocks stand. Its files are laid out wrong
  on purpose, each in the ways its name says. `layout/indent/` is for
  `indentation` alone: every file there is correctly indented code of one
  shape (calls in chains, lambdas, arrays, `switch` rules, bodies without
  braces) with some lines moved, and what counts is which lines are
  reported once one is. `layout/blank/` is for `empty-line-separator` and
  `layout/wrapped/` for `no-line-wrap`. Checkstyle reports a few lines of
  these files for `Indentation` that WeaveJig does not, and the other way
  round, all of them in layouts no one writes (a `(` that starts a line, a
  type on the line after its modifiers); `IndentNestedLambdas.java` has the
  one shape that real code has, a block lambda in a chain inside another.
- `checkstyle/` is for the opt-in rules that mirror the rest of
  Checkstyle's checks, one file to a rule or a family of rules. Checkstyle
  does not look into the `->` rules of a `switch` that ends a `case`, so it
  sees a fall through in two lines of `SwitchLabels.java` and
  `Switches.java` where there is none.
- `pmd/` is for the rules that mirror PMD. Each file is named after the rule
  or the family of rules it probes. PMD knows the classes of the JDK and of
  the libraries it ships with (Guava, Commons IO, Commons Lang, Gson, jsoup
  and SLF4J among them), and nothing else, so these files use names that
  are declared nowhere (`Unknown`) to probe what a rule does without a
  type. They parse; they are not meant to compile.

Only `takeover/undocumented/` has a `package-info.java`, there for the rules
about that file; that every other directory lacks one is what trips
`javadoc-package`. `NoPackage.java` declares no package, for
`package-declaration`.

A few findings of PMD's are left unmatched on purpose, because they come
from PMD being run without the classes the code is compiled against, and
would be wrong for a project that has them:

- a wildcard import PMD cannot resolve is unused to it, as in
  `Imports.java` and `takeover/StaticStarImports.java`; `unnecessary-import`
  reports no wildcard import as unused, since its fix would remove one
  that is needed;
- `clone()` in a class whose superclass PMD cannot see is taken to
  override `Object`'s, as in `pmd/UselessOverridesMore.java`, where
  `clone-method-must-implement-cloneable` and
  `public-member-in-non-public-type` give the superclass the benefit of
  the doubt;
- an exception whose class PMD cannot see is caught by every `catch` to it,
  as in `pmd/CaughtInPlace.java` and `pmd/Exceptions.java`;
  `exception-as-flow-control` says nothing about one.

A few more are left because PMD does not follow what the code does:

- `immutable-field` reports a field that only an initializer block, or the
  initializer of another field, assigns, as in `pmd/SingularField.java`; and
  none that could not be `final`, such as one an `assert` assigns;
- `unused-assignment` takes a field to be read by whoever comes next once a
  method returns or throws, and a `volatile` one by other threads, and knows
  that the right side of `&&` and `||` may not run outside a condition too.

And a few of WeaveJig's have no match, because PMD needs the classes to
report anything at all: `use-correct-exception-logging` in
`pmd/ExceptionLogging.java`. PMD reports the same lines of that file once it
is given Commons Logging's `Log` with `--aux-classpath`. The rules about the
messages and the arguments of JUnit's assertions, in `pmd/Assertions*.java`,
and those about EJBs that a wildcard import names, in `pmd/EjbNames.java` and
`pmd/EjbFields.java`, are the same: PMD knows neither library here.

`diagnostics.txt` lists what WeaveJig reports for these files, with every
rule switched on. The linter's tests check that it still does, so a change in
behaviour shows up without a JDK at hand. After an intended change, score the
smoke corpus to see that the reference tools agree, then regenerate the list:

```bash
WEAVEJIG_UPDATE_FIXTURES=1 cargo test -p weavejig-linter --test probes
```

These files are test inputs. Do not reformat them: `Layout.java` has tabs, a
long line and no final newline on purpose, the Javadoc probes are about
how comments are laid out, and the files of `layout/` are nothing but how
they are laid out.

google-java-format's output is matched for all of them but
`javadoc/Malformed.java`, which has a `</ul>` that closes nothing.

Checkstyle does not read Javadoc in Markdown (`///`), so to it, what such a
comment documents has no Javadoc, and an import that only one refers to is
unused. WeaveJig reads both kinds, as PMD does; `pmd/DanglingDocLines.java`
has examples.
