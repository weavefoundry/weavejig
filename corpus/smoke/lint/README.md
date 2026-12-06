# Lint probes

Hand-written Java that breaks each lint rule, and comes close to breaking it,
in as many ways as could be thought of. The files are scored like the rest of
the smoke corpus (`cargo xtask score`), which compares what WeaveJig reports
for them with what Checkstyle and PMD report.

The four directories hold the probes of the rules that came later:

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
  the doubt.

`diagnostics.txt` lists what WeaveJig reports for these files, with every
rule switched on. The linter's tests check that it still does, so a change in
behaviour shows up without a JDK at hand. After an intended change, score the
smoke corpus to see that the reference tools agree, then regenerate the list:

```bash
WEAVEJIG_UPDATE_FIXTURES=1 cargo test -p weavejig-linter --test probes
```

These files are test inputs. Do not reformat them: `Layout.java` has tabs, a
long line and no final newline on purpose, and the Javadoc probes are about
how comments are laid out.

Twenty-four of the probes in the four directories are also where the
formatter's output is not yet google-java-format's, mostly in how it reflows
Javadoc that is malformed or oddly laid out, and in how it wraps the long
lines some probes are made of. `cargo xtask score --show 30` lists them.
