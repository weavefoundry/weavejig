# Scoring

`cargo xtask score` prints the scores from [Measuring progress](../README.md#measuring-progress). With no arguments it uses the smoke corpus in this repository, and measures whatever it has the references for; the parser score needs only a JDK.

```bash
cargo xtask fetch references          # google-java-format, Checkstyle and PMD
cargo xtask fetch corpus --set dev    # the development codebases
cargo xtask score --set dev --show 20 # scores, and the first 20 disagreements per part
```

The formatter is scored twice. The second row, `scrambled`, formats each file after its whitespace has been rewritten into another style (other indentation, other line wrapping, braces on their own line), keeping every token and comment. Much of the corpus is already in google-java-format style, so the first row alone would mostly test leaving formatted code alone. To see the scrambled input for a disagreement:

```bash
cargo xtask scramble path/to/File.java
```

Under the totals, the formatter's score is broken down twice: by codebase, and by the kind of difference in each file that does not match. Both are counts, so they are printed for the held-out set as well.

| Kind | The outputs differ in |
|---|---|
| line wrapping | where lines break, or how they are indented |
| Javadoc | Javadoc comments only |
| text blocks | the whitespace inside text blocks only |
| Javadoc and text blocks | both of those, and nothing else |
| blank lines | empty lines only |
| tokens or comment text | the tokens themselves: a string split elsewhere, an import kept or removed, a `//` comment wrapped differently |

Each disagreement that `--show` lists names its kind and the first line that differs.

The formatter differs from google-java-format on purpose in two places. A Markdown comment that google-java-format does not reflow, such as one with indented code in it, keeps its text, but its lines all get the indentation of the code they are above; google-java-format indents only the first one. And a file that google-java-format fails on is formatted if it is valid Java; such files are not scored.

Where google-java-format changes its own output when it runs again, so does WeaveJig, in the same way: mostly after wrapping a long comment at the end of a line, or splitting a string that was concatenated already. That is rare (28 of 4,341 files of Kafka's clients, Tomcat and Commons Lang), and a second run settles it, but `format --check` can fail once right after a codebase is formatted for the first time.

Reference tool versions and corpus commits are pinned in [`scoring.toml`](../scoring.toml); downloads go to `.weavejig/` and are checked against the pinned SHA-256. The harness looks for a JDK in `WEAVEJIG_JAVA_HOME`, `JAVA_HOME`, then `PATH`.

The `held-out` set is for measuring only. `cargo xtask score --set held-out` prints totals and never lists individual disagreements: do not inspect its files to fix a score.

The linter is scored rule by rule, and the table of rules is printed under the totals. To work on one rule, or some, separated by commas:

```bash
cargo xtask score --set dev --part linter --rule magic-number --show 50
```

- Checkstyle and PMD are each run with exactly the checks WeaveJig mirrors, with default options (`xtask/src/lint_score.rs` lists the few properties set to match a WeaveJig default). Their output is kept in `.weavejig/cache/` and reused while the checks and the files stay the same; `--no-cache` runs them again.
- A diagnostic matches Checkstyle's if it starts on the same line. PMD often reports the same finding a line or two away, on the statement under an `if` where Checkstyle names the `if`, so a diagnostic matches PMD's if it covers the line PMD reports.
- PMD is run without a class path, so it does not know the classes of the libraries that a codebase uses, or of its other files. Where PMD guesses and WeaveJig does not, or the other way round, they disagree. Three rules about assertions (`unit-test-assertions-should-include-message`, `simplifiable-test-assertion` and `assert-equals-argument-order`) report nothing at all in PMD without JUnit, which would say nothing about WeaveJig's; they are left out unless `--rule` names them.
- The `Coverage` rows run Checkstyle's bundled `sun_checks` and `google_checks`, and PMD's `quickstart`, and count how many of their diagnostics come from checks with a rule. Under them, `--show` lists the checks without a rule, most frequent first: what to add next.
- The `Options` row is for what the first row cannot see: a rule under other options than its defaults. `xtask/src/variants.rs` lists settings of Checkstyle's checks, each a check with a property or two set to something that changes what real code is reported for. Checkstyle is run with each over a sample of the corpus, and WeaveJig with what `weavejig migrate` makes of the same module, so the row measures the options and their conversion together. Every property a rule takes over should be there at least once.
- The `Takeover` rows are for the codebases that name a `checkstyle-config` or a `pmd-ruleset` in `scoring.toml`. The reference is run with that configuration from the codebase's directory, as its build runs it, less the checks and properties that the reference version no longer has, which the row lists. WeaveJig is run with what `weavejig migrate` makes of the same file. `checkstyle-properties` are the properties the codebase's build sets for its configuration (`${importControlFile}`, say), given to both; `config_loc`, `basedir` and the properties of the codebase's `pom.xml` are found without being listed. A file counts if both report the same rules on the same lines, which for a project that passes its own checks mostly means nothing at all; the row also gives the diagnostics that match, and names the configuration's checks that have no rule.
- Since a project's own code says little about its configuration, each configuration has a second row, `on other code`: the same comparison over a sample of the other codebases, which the configuration was not written for and so has something to say about. Layout checks are left out there, and the score is the share of diagnostics that match. `--part takeover` runs these rows alone, and `--config <codebase>` only those of one codebase's configuration.
- The references' output is cached check by check, so a new rule costs one check over the corpus.
