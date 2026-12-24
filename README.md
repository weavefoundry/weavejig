# WeaveJig

A fast, native linter and formatter for Java in a single binary. Written in Rust. No JVM required.

## Goal

Replace google-java-format, Checkstyle, and PMD with one tool and one config file.

## Outcomes

1. **Formatter:** output identical to google-java-format, verified against large open-source codebases.
2. **Linter:** the most-used syntax-level Checkstyle and PMD rules, with automatic fixes.
3. **One binary, one config:** starts in milliseconds and works with Maven, Gradle, or no build tool.
4. **Machine-readable output:** JSON diagnostics with exact locations and fixes, for editors, CI, and coding agents.

## Measuring progress

Each part is scored against an existing tool, over a corpus of open-source Java:

| Part | Reference | Score |
|---|---|---|
| Parser | `javac` | Share of files accepted or rejected the same way |
| Formatter | google-java-format | Share of files with identical output |
| Linter | Checkstyle, PMD | Share of diagnostics matching by rule and line |

The linter has a second score, coverage: of the diagnostics that Checkstyle's own `sun_checks` and `google_checks` configurations and PMD's `quickstart` ruleset report, the share that comes from checks WeaveJig has a rule for. Agreement says how good the rules are; coverage says how many there are.

And a third, takeover, for the codebases of the corpus that are checked with Checkstyle or PMD themselves: `weavejig migrate` converts the project's own configuration, and the score is the share of its files for which WeaveJig then reports exactly what the other tool reports with the original. This is the goal measured directly: one tool in the place of another, on a real project, with the project's own rules.

- Build the scoring harness first: one command that prints these scores.
- Keep a held-out set of codebases that is never used during development.
- Reimplement from documentation and observed behaviour. Do not translate the reference tools' source (Checkstyle is LGPL).

## Non-goals

- Type-aware analysis (Error Prone, NullAway)
- Kotlin and other JVM languages
- Building or dependency management

## Status

Early development. Everything below runs, but nothing is at parity yet: do not rely on it for real code.

| Part | What exists |
|---|---|
| Parser | Hand-written, lossless, error-tolerant, written for the Java 21 grammar. Agrees with `javac` on 29,415 of 29,419 dev-corpus files and on 9,740 of 9,742 held-out files. The 4 dev disagreements are JUnit tests that use unnamed variables (`_`), which are Java 22: `javac` 21 rejects them. The 2 held-out ones are files `javac` accepts and WeaveJig does not. |
| Formatter | Formats whole files in google-java-format style, Javadoc included. 97.0% of dev-corpus files (28,483 of 29,357) come out identical to google-java-format 2.0.0, and 93.6% of held-out files (9,117 of 9,738). By codebase, the dev corpus matches between 94.7% (rocketmq) and 100% (gson): the codebases that are not written in google-java-format's style to begin with (kafka, tomcat, rocketmq, zookeeper, spark) are where it is furthest off. As google-java-format does, long string literals are split at word boundaries, long trailing `//` comments continue on lines under their start, modifiers are put in JLS order, unused imports and tokens that do nothing are removed, text blocks are re-indented, and lists that the source writes as tables keep their rows. Not done: a tail of wrapping and comment-placement cases differs (634 of the 874 dev files differ in line wrapping alone), most of it around `//` comments inside expressions, and so does Javadoc that is malformed or laid out unusually: 50 of the 238 smoke-corpus files that google-java-format accepts, all of them probes written for the lint rules and 26 of them the layout probes, which are odd layouts on purpose, come out differently. |
| Linter | 392 rules, 46 with fixes; 51 run by default and the rest are opt-in. 186 mirror Checkstyle checks as they are by default, and two more (`import-control`, `unused-local-variable`) are Checkstyle's once configured: with default options their diagnostics match Checkstyle on 3,359,674 of 3,359,889 in the dev corpus. 27 of the 186 are Checkstyle's checks about layout (indentation, whitespace, wrapping, braces, blank lines, the order of imports), each with a fix, for a project that keeps its own style: they match on 1,647,238 of 1,647,333, and `indentation`, the one with the most to get wrong, on 1,295,583 of 1,295,668. 210 mirror PMD rules, 5 of them also a Checkstyle check, matching on 1,258,974 of 1,261,317. Rules take options, a rule can run several times with different ones, and diagnostics can be suppressed in the source, by comments or by file, and have severities. Under options other than the defaults (388 settings of 139 rules, each converted by `migrate`), 2,051,540 of 2,051,988 diagnostics match on a sample of the dev corpus. Coverage: the rules account for all of what Checkstyle's `sun_checks` reports on the dev corpus, layout checks included, and for 99.7% of what `google_checks` reports; setting aside rules that need types, for 89.3% of what PMD's `quickstart` reports. The held-out corpus has not been scored since the layout rules were added. Without them, 488,514 of 488,705 diagnostics matched Checkstyle there and 331,629 of 332,788 PMD, 464,868 of 465,058 under other options, and coverage, layout checks set aside, was 100%, 98.3% and 94.1%. |
| Takeover | Twelve dev codebases carry a Checkstyle configuration of their own (commons-lang, zxing, junit-framework, kafka, zookeeper, tomcat, rocketmq, commons-collections, commons-io, mockito, spark, iceberg) and two a PMD ruleset (commons-lang, commons-io). There is a rule for every check and every rule those fourteen configurations use. With the migrated configuration, layout checks included, WeaveJig reports what Checkstyle reports with the original on every file of eleven codebases and on all but one of spark's (25,339 of 25,340 files), and what PMD reports on 570 of 571 files of commons-io and all of commons-lang. Run over a sample of the other codebases, where a configuration has more to say, the twelve Checkstyle configurations match on 250,712 of 250,727 diagnostics, layout checks left out for their number, and commons-io's PMD ruleset on 1,838 of 1,895. The held-out corpus says how far that carries to configurations nothing was written against; what follows was measured before the layout rules, when layout checks were not taken over. Of its five Checkstyle configurations, three load and all three are taken over on every file (calcite, bookkeeper and jmeter: 6,365 files), with 99.9% and 100.0% of diagnostics matching on other code for two and 93.4% for calcite's (1,257 extra); the other two (commons-compress, commons-codec) the pinned Checkstyle cannot load as the harness runs it, so they are not scored. Its two PMD rulesets fare worse: commons-compress's on 635 of 641 files, commons-codec's on 55 of 186, because they use rules there is no counterpart for yet (`LocalVariableDeclarationShouldBeAtStartOfBlock` alone is 3,350 of its diagnostics). |
| Not done | Checkstyle: `VariableDeclarationUsageDistance`, which `google_checks` uses, the checks of `module-info.java`, and `JavadocStyle`, which the pinned Checkstyle no longer has; `import module` is not parsed. A few of Checkstyle's own quirks are not reproduced: where `FinalLocalVariable` and `UnusedLocalVariable` lose track of a variable across a `switch` or a nested class. `indentation` is furthest from Checkstyle where the option `force-strict-condition` is set (117,333 of 117,467 diagnostics match on the dev sample) and where the offsets are set apart from each other in code that is laid out some other way; a line that a statement runs on to is not measured where a comment starts it; and in layouts no one writes on purpose (a `(` that starts a line, a type on the line after its modifiers) the two can differ. PMD: `GuardLogStatement`, by far the most frequent rule of `quickstart` without a counterpart, then `PreserveStackTrace`, `SingularField`, `UnusedReturnValue`, `UseCollectionIsEmpty`, and anything that needs the types of the whole program. Where PMD, run without the classes a project is compiled against, reports what it could not know (a wildcard import it cannot resolve as unused, `clone()` under a superclass it cannot see), WeaveJig does not follow it; where PMD knows a class only because it ships with the library (Guava, Commons IO), WeaveJig knows the JDK's and those libraries' best-known classes and no more. The PMD rules furthest from the reference on the dev corpus are `unnecessary-import` (50 of 291 diagnostics matched, the rest being imports PMD calls unused for those two reasons), `non-exhaustive-switch` (168 of 418) and `useless-overriding-method` (51 of 81). |
| CLI | `check`, `format`, `rules`, `migrate` and a language server; text, JSON, SARIF, GitHub and Checkstyle XML output; `weavejig.toml`, with rule selection, rule options, severities, per-file ignores and suppressions. `migrate` writes a `weavejig.toml` from a Checkstyle configuration, with its properties, suppressions file, comment filters, header and import-control files, or from a PMD ruleset, and lists what it could not carry over. |
| Scoring | `cargo xtask score` for the parser (`javac`), formatter (google-java-format) and linter (Checkstyle and PMD), rule by rule, with rules under other options than their defaults, coverage against Checkstyle's bundled configurations, and takeover of the corpus's own, each on its own code and on the others'. The formatter's score is broken down by codebase and by kind of difference. The dev corpus is 15 codebases and about 29,400 files; the held-out corpus is 7. |

The formatter never changes anything but whitespace, import order, the wrapping of comments, the splitting of long string literals, the indentation of text blocks, the order of modifier keywords, which imports there are and whether a few tokens that do nothing are there: it checks its own output against the input, and refuses to write a file if any token would differ or any comment would gain or lose text. A string literal may only become, or be merged from, literals joined by `+` whose text, put together, is the same. A text block may only be re-indented, or have its closing delimiter moved to a line of its own behind a `\`: the string the compiler reads from it must be the same. Modifier keywords may only trade places with keywords not separated from them by an annotation. An import may only go if nothing in the output uses its simple name, or if it imports from `java.lang` or the file's own package; any other wildcard import always stays. The tokens that may go are the `;` of an empty statement in a block or of an empty declaration, the `()` of an annotation without values, and the parentheses around a single lambda parameter that has no type.

## Usage

```bash
cargo install --path crates/weavejig
```

```bash
weavejig check                      # lint the current directory
weavejig check --fix src/           # apply fixes
weavejig check --diff               # show what `--fix` would change
weavejig check --select all         # every rule, not only the default ones
weavejig check --output-format json # diagnostics for tools
weavejig format                     # format in place
weavejig format --check             # exit 1 if anything would change
weavejig format --diff              # show what would change
weavejig format --lines 10:20 A.java # only these lines
weavejig rules                      # list the lint rules
weavejig rules magic-number         # describe one, by its id or by Checkstyle's or PMD's name for it
weavejig migrate checkstyle.xml     # print a weavejig.toml that does what a Checkstyle configuration does
weavejig server                     # run as a language server
weavejig completions bash           # print a script that completes commands in a shell
```

Directories are searched for `.java` files, skipping anything in `.gitignore`. In place of files, `-` is standard input; `--stdin-filename` says which file it is the text of, for the configuration, the rules about file names and the report:

```bash
weavejig format - --stdin-filename src/Foo.java < src/Foo.java
```

Exit status: `0` nothing to report, `1` problems found or files need formatting, `2` WeaveJig could not do what was asked.

### Output

`weavejig check` writes one line per problem. `--output-format` has the others:

| Format | For |
|---|---|
| `text` | people, and editors that read `file:line:column` |
| `summary` | seeing how many problems each rule finds, when choosing rules |
| `json` | [tools and coding agents](#json-output) |
| `github` | GitHub Actions, which shows the problems on the lines of a pull request |
| `sarif` | code scanning services |
| `checkstyle` | whatever reads the XML that Checkstyle writes |

### Editors

`weavejig server` speaks the Language Server Protocol on standard input and output: diagnostics as you type, a quick fix for each that has one, a `source.fixAll.weavejig` action, and formatting of a file or a selection. It uses the nearest `weavejig.toml` above each file. In Neovim, for one:

```lua
vim.lsp.config("weavejig", {
  cmd = { "weavejig", "server" },
  filetypes = { "java" },
  root_markers = { "weavejig.toml", ".git" },
})
vim.lsp.enable("weavejig")
```

### Configuration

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

`select = ["all"]` runs every rule. `weavejig rules` lists the rules, marking the opt-in ones; `weavejig rules --output-format json` adds each rule's options with their types and defaults. Options that are patterns are regular expressions as Java writes them, so that a pattern from a Checkstyle or PMD configuration means what it meant there: `\Q...\E`, possessive quantifiers, look-around and backreferences included. A pattern that needs none of the last two is matched in linear time by [Rust's `regex` crate](https://docs.rs/regex/latest/regex/#syntax); one that does, by a backtracking engine.

Diagnostics have a severity, `warning` unless the configuration says otherwise, for all rules or for one. It is in both outputs, and `fail-on` makes it decide the exit status: with `fail-on = "error"`, warnings are reported and `check` still exits 0.

### Coming from Checkstyle or PMD

```bash
weavejig migrate config/checkstyle.xml --output weavejig.toml
weavejig migrate checkstyle.xml pmd-ruleset.xml   # both, into one configuration
weavejig migrate checkstyle.xml --property config_loc=config/checkstyle   # what the build sets for `${config_loc}`
```

- Each Checkstyle module that names a check with a rule becomes a selected rule, and its properties the rule's options, `tokens` included: the kinds of token a check is limited to become the kinds of declaration or statement the rule is. A check that is configured several times becomes a rule that runs several times.
- A module's `severity`, its `id` and its custom messages carry over, and so does the severity of the `Checker`. A module with severity `ignore` is left out.
- `${name}` in a value is replaced by the property of that name, given with `--property` as Maven and Gradle give Checkstyle theirs. `${config_loc}` is the directory of the configuration unless it is given. A value that still refers to a property takes the `default` the configuration has for it, or is taken as written, with a note.
- A `SuppressionFilter`'s file is read, and its entries become `[[lint.suppressions]]`, those by `id` too. `SuppressionCommentFilter`, `SuppressWithNearbyCommentFilter` and the two filters that read plain text become `[[lint.suppression-comments]]`. `@SuppressWarnings` and, where no filter says otherwise, `CHECKSTYLE:OFF` comments work without being asked for.
- Files a check reads are read too: a `Header`'s `headerFile` becomes the rule's `header`, and `ImportControl`'s file is used as it is, by `import-control`.
- Checks about layout (indentation, whitespace, where lines wrap and braces go, blank lines, the order of imports) carry over like the rest, with their options and tokens, so a project keeps the style it has: `check --fix` then puts code into that style. A project that takes up `weavejig format` instead can drop them.
- A PMD ruleset's references to rules, or to whole categories with exclusions, select the rules that mirror them, and the properties of a rule become its options. Patterns are anchored, since PMD matches whole names. A rule that also mirrors a Checkstyle check keeps PMD's defaults: they are written out where they differ. Rules under the names they had before PMD 7 are found too.
- Where Checkstyle and PMD draw a line differently, as `EmptyBlock` and `EmptyControlStatement` do, each has a rule of its own, and the PMD one is named after PMD's: `empty-control-statement`.
- Where PMD has a rule that WeaveJig only has a near relative of (`ModifierOrder`, whose relative is Checkstyle's), the relative is selected and a note says so.
- Checkstyle's `UnusedLocalVariable` becomes `unused-local-variable`, which mirrors PMD's rule of that name, with the options that make it Checkstyle's: no names and no `@SuppressWarnings("unused")` excuse a variable, the resources of a `try` are left alone, and `x += 1` uses `x`.
- What has no counterpart is listed on standard error, one note each: checks without a rule, checks of files that are not Java, PMD rules that need the types of the whole program, properties without an option, suppressions by line or by message. Nothing is dropped silently.

The result selects exactly the rules the configuration asked for, so it is also where to see what WeaveJig would not check that the other tool did.

### Suppressing diagnostics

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

### JSON output

`weavejig check --output-format json` prints one object:

```json
{
  "version": 1,
  "diagnostics": [
    {
      "file": "src/Foo.java",
      "rule": "upper-ell",
      "severity": "warning",
      "message": "long literal should use an upper-case `L` suffix",
      "range": {
        "start": { "line": 6, "column": 33, "offset": 102 },
        "end": { "line": 6, "column": 36, "offset": 105 }
      },
      "fix": {
        "description": "use an upper-case `L`",
        "edits": [
          {
            "range": {
              "start": { "line": 6, "column": 35, "offset": 104 },
              "end": { "line": 6, "column": 36, "offset": 105 }
            },
            "replacement": "L"
          }
        ]
      }
    }
  ],
  "errors": [],
  "summary": {
    "files_checked": 1,
    "files_with_diagnostics": 1,
    "diagnostics": 1,
    "fixable": 1,
    "fixed": 0,
    "failing": 1
  }
}
```

Lines and columns are 1-based; columns count Unicode code points. `offset` is a 0-based byte offset into the UTF-8 file. Ranges are half-open. `fix` is `null` when a diagnostic has no automatic fix; a fix's edits never overlap and must be applied together. Syntax errors are reported as rule `syntax-error` with severity `error`. `errors` lists the files that could not be read or written, each with a `file` and a `message`. `failing` counts the diagnostics severe enough to fail the run, which is all of them unless `fail-on` is set.

`weavejig format --output-format json` prints the files that change, the syntax errors of those that are not Java, and the other failures:

```json
{
  "version": 1,
  "changed": ["src/Foo.java"],
  "diagnostics": [],
  "errors": [],
  "summary": { "changed": 1, "unchanged": 12, "failed": 0 }
}
```

### Rules

A rule mirrors a Checkstyle check unless marked as PMD's, and with default options reports what that check reports with its own. The rules about Javadoc read a comment as Checkstyle does: where it documents a declaration at all, and, like Checkstyle, they report nothing for a comment whose HTML does not add up (a `</p>` that closes nothing, `List<K, V>` outside `{@code}`). Three rules differ on purpose. `line-length` allows 100 columns, the formatter's width, where Checkstyle allows 80. `final-class` and `redundant-modifier` leave out a few cases where Checkstyle asks for a change that would not compile or would change what the code means.

Twenty-seven rules are about layout, for a project that keeps a style of its own instead of the formatter's: `indentation`, `comments-indentation`, `left-curly`, `right-curly`, `google-right-curly`, `whitespace-around`, `whitespace-after`, `no-whitespace-after`, `no-whitespace-before`, `no-whitespace-before-case-default-colon`, `generic-whitespace`, `array-bracket-no-whitespace`, `single-space-separator`, `whitespace-before-empty-body`, `paren-pad`, `typecast-paren-pad`, `method-param-pad`, `empty-for-initializer-pad`, `empty-for-iterator-pad`, `operator-wrap`, `separator-wrap`, `no-line-wrap`, `empty-line-separator`, `annotation-location`, `import-order`, `custom-import-order` and `text-block-google-style-formatting`. All are opt-in and all have fixes. A fix adds, removes or moves whitespace and line breaks, moves an operator or a separator to the other side of a line break, or puts imports in order: no token is added or dropped, and comments keep their text. A few diagnostics have no fix, where there is no one place to put a thing: a `;` that stands alone on a line, a text block whose opening quotes would have to move away from the `=`, or where a fix would do harm: `- -x`, which would become `--x`, and imports with a comment after the last, which would end up next to another import. `indentation` measures as Checkstyle does, by what a line is part of, so the same line can be right at more than one indentation; its fix moves a line to the nearest of them, and after one pass the lines inside follow in the next, which `--fix` runs until nothing changes.

| Rule | Mirrors | Default | Fix | Options |
|---|---|---|---|---|
| `abbreviation-as-word-in-name` | AbbreviationAsWordInName |  |  | `tokens`, `allowed-abbreviation-length`, `allowed-abbreviations`, `ignore-final`, `ignore-static`, `ignore-static-final`, `ignore-overridden-methods` |
| `abstract-class-name` | AbstractClassName |  |  | `format`, `ignore-modifier`, `ignore-name` |
| `abstract-class-without-abstract-method` | PMD AbstractClassWithoutAbstractMethod |  |  |  |
| `abstract-class-without-any-method` | PMD AbstractClassWithoutAnyMethod |  |  |  |
| `add-empty-string` | PMD AddEmptyString |  |  |  |
| `annotation-location` | AnnotationLocation |  | yes | `allow-sameline-multiple-annotations`, `allow-sameline-parameterized-annotation`, `allow-sameline-single-parameterless-annotation`, `tokens` |
| `annotation-use-style` | AnnotationUseStyle |  |  | `element-style`, `closing-parens`, `trailing-array-comma` |
| `anon-inner-length` | AnonInnerLength |  |  | `max` |
| `append-character-with-char` | PMD AppendCharacterWithChar |  |  |  |
| `array-bracket-no-whitespace` | ArrayBracketNoWhitespace |  | yes |  |
| `array-is-stored-directly` | PMD ArrayIsStoredDirectly |  |  |  |
| `array-trailing-comma` | ArrayTrailingComma |  |  | `always-demand-trailing-comma` |
| `array-type-style` | ArrayTypeStyle | yes | yes | `java-style` |
| `assignment-in-operand` | PMD AssignmentInOperand |  |  | `allow-if`, `allow-for`, `allow-while`, `allow-do-while`, `allow-switch`, `allow-increment-decrement` |
| `at-least-one-constructor` | PMD AtLeastOneConstructor |  |  | `ignored-annotations` |
| `atclause-order` | AtclauseOrder |  |  | `tag-order`, `target` |
| `avoid-accessibility-alteration` | PMD AvoidAccessibilityAlteration |  |  |  |
| `avoid-array-loops` | PMD AvoidArrayLoops |  |  |  |
| `avoid-branching-statement-as-last-in-loop` | PMD AvoidBranchingStatementAsLastInLoop |  |  | `check-break-loop-types`, `check-continue-loop-types`, `check-return-loop-types` |
| `avoid-calling-finalize` | PMD AvoidCallingFinalize |  |  |  |
| `avoid-catching-generic-exception` | PMD AvoidCatchingGenericException |  |  | `types-that-should-not-be-caught` |
| `avoid-decimal-literals-in-big-decimal-constructor` | PMD AvoidDecimalLiteralsInBigDecimalConstructor |  |  |  |
| `avoid-deeply-nested-if-stmts` | PMD AvoidDeeplyNestedIfStmts |  |  | `problem-depth` |
| `avoid-dollar-signs` | PMD AvoidDollarSigns |  |  |  |
| `avoid-double-brace-initialization` | AvoidDoubleBraceInitialization |  |  |  |
| `avoid-duplicate-literals` | PMD AvoidDuplicateLiterals |  |  | `max-duplicate-literals`, `minimum-length`, `skip-annotations`, `exception-list` |
| `avoid-escaped-unicode-characters` | AvoidEscapedUnicodeCharacters |  |  | `allow-escapes-for-control-characters`, `allow-by-tail-comment`, `allow-if-all-characters-escaped`, `allow-non-printable-escapes` |
| `avoid-field-name-matching-method-name` | PMD AvoidFieldNameMatchingMethodName |  |  |  |
| `avoid-field-name-matching-type-name` | PMD AvoidFieldNameMatchingTypeName |  |  |  |
| `avoid-file-stream` | PMD AvoidFileStream |  |  |  |
| `avoid-inline-conditionals` | AvoidInlineConditionals |  |  |  |
| `avoid-instanceof-checks-in-catch-clause` | PMD AvoidInstanceofChecksInCatchClause |  |  |  |
| `avoid-instantiating-objects-in-loops` | PMD AvoidInstantiatingObjectsInLoops |  |  |  |
| `avoid-literals-in-if-condition` | PMD AvoidLiteralsInIfCondition |  |  | `ignore-magic-numbers`, `ignore-expressions` |
| `avoid-message-digest-field` | PMD AvoidMessageDigestField |  |  |  |
| `avoid-multiple-unary-operators` | PMD AvoidMultipleUnaryOperators |  |  |  |
| `avoid-nested-blocks` | AvoidNestedBlocks | yes |  | `allow-in-switch-case` |
| `avoid-no-argument-super-constructor-call` | AvoidNoArgumentSuperConstructorCall |  |  |  |
| `avoid-print-stack-trace` | PMD AvoidPrintStackTrace |  |  |  |
| `avoid-reassigning-loop-variables` | PMD AvoidReassigningLoopVariables |  |  | `foreach-reassign`, `for-reassign` |
| `avoid-reassigning-parameters` | PMD AvoidReassigningParameters |  |  |  |
| `avoid-rethrowing-exception` | PMD AvoidRethrowingException |  |  |  |
| `avoid-star-import` | AvoidStarImport, PMD OnDemandImport | yes |  | `allow-static-imports-from`, `allow-class-imports`, `allow-static-member-imports`, `excludes`, `max-allowed-star-imports`, `allow-type-imports-from` |
| `avoid-static-import` | AvoidStaticImport |  |  | `excludes` |
| `avoid-string-buffer-field` | PMD AvoidStringBufferField |  |  |  |
| `avoid-synchronized-at-method-level` | PMD AvoidSynchronizedAtMethodLevel |  |  |  |
| `avoid-synchronized-statement` | PMD AvoidSynchronizedStatement |  |  |  |
| `avoid-thread-group` | PMD AvoidThreadGroup |  |  |  |
| `avoid-throwing-new-instance-of-same-exception` | PMD AvoidThrowingNewInstanceOfSameException |  |  |  |
| `avoid-throwing-null-pointer-exception` | PMD AvoidThrowingNullPointerException |  |  |  |
| `avoid-throwing-raw-exception-types` | PMD AvoidThrowingRawExceptionTypes |  |  |  |
| `avoid-using-hard-coded-ip` | PMD AvoidUsingHardCodedIP |  |  | `check-address-types` |
| `avoid-using-native-code` | PMD AvoidUsingNativeCode |  |  |  |
| `avoid-using-octal-values` | PMD AvoidUsingOctalValues |  |  | `strict` |
| `avoid-using-volatile` | PMD AvoidUsingVolatile |  |  |  |
| `big-integer-instantiation` | PMD BigIntegerInstantiation |  |  |  |
| `boolean-expression-complexity` | BooleanExpressionComplexity |  |  | `max`, `tokens` |
| `boolean-get-method-name` | PMD BooleanGetMethodName |  |  | `check-parameterized-methods`, `include-wrapped-type` |
| `broken-null-check` | PMD BrokenNullCheck |  |  |  |
| `call-super-in-constructor` | PMD CallSuperInConstructor |  |  |  |
| `catch-parameter-name` | CatchParameterName |  |  | `format` |
| `check-result-set` | PMD CheckResultSet |  |  |  |
| `check-skip-result` | PMD CheckSkipResult |  |  |  |
| `class-cast-exception-with-to-array` | PMD ClassCastExceptionWithToArray |  |  |  |
| `class-data-abstraction-coupling` | ClassDataAbstractionCoupling |  |  | `max`, `excluded-classes`, `excluded-packages`, `exclude-classes-regexps` |
| `class-fan-out-complexity` | ClassFanOutComplexity |  |  | `max`, `excluded-classes`, `excluded-packages`, `exclude-classes-regexps` |
| `class-member-implied-modifier` | ClassMemberImpliedModifier |  |  | `violate-implied-static-on-nested-enum`, `violate-implied-static-on-nested-interface`, `violate-implied-static-on-nested-record` |
| `class-naming-conventions` | PMD ClassNamingConventions |  |  | `class-pattern`, `abstract-class-pattern`, `interface-pattern`, `enum-pattern`, `annotation-pattern`, `utility-class-pattern`, `test-class-pattern` |
| `class-type-parameter-name` | ClassTypeParameterName |  |  | `format` |
| `class-with-only-private-constructors-should-be-final` | PMD ClassWithOnlyPrivateConstructorsShouldBeFinal |  |  |  |
| `clone-method-must-be-public` | PMD CloneMethodMustBePublic |  |  |  |
| `clone-method-must-implement-cloneable` | PMD CloneMethodMustImplementCloneable |  |  |  |
| `clone-method-return-type-must-match-class-name` | PMD CloneMethodReturnTypeMustMatchClassName |  |  |  |
| `cognitive-complexity` | PMD CognitiveComplexity |  |  | `report-level` |
| `collapsible-if-statements` | PMD CollapsibleIfStatements |  |  |  |
| `comment-default-access-modifier` | PMD CommentDefaultAccessModifier |  |  | `regex`, `check-top-level-types`, `ignored-annotations` |
| `comment-size` | PMD CommentSize |  |  | `max-lines`, `max-line-length` |
| `comments-indentation` | CommentsIndentation |  | yes | `tokens`, `tab-width` |
| `confusing-ternary` | PMD ConfusingTernary |  |  | `ignore-else-if`, `null-check-branch` |
| `consecutive-appends-should-reuse` | PMD ConsecutiveAppendsShouldReuse |  |  |  |
| `consecutive-literal-appends` | PMD ConsecutiveLiteralAppends |  |  | `threshold` |
| `constant-name` | ConstantName |  |  | `format`, `apply-to-public`, `apply-to-protected`, `apply-to-package`, `apply-to-private` |
| `constants-in-interface` | PMD ConstantsInInterface |  |  | `ignore-if-has-methods` |
| `constructors-declaration-grouping` | ConstructorsDeclarationGrouping |  |  | `order-by-increasing-parameter-count` |
| `covariant-equals` | CovariantEquals | yes |  |  |
| `custom-import-order` | CustomImportOrder |  | yes | `custom-import-order-rules`, `standard-package-reg-exp`, `third-party-package-reg-exp`, `special-imports-reg-exp`, `separate-line-between-groups`, `sort-imports-in-group-alphabetically` |
| `cyclomatic-complexity` | CyclomaticComplexity |  |  | `max`, `switch-block-as-single-decision-point`, `tokens` |
| `cyclomatic-complexity-pmd` | PMD CyclomaticComplexity |  |  | `class-report-level`, `method-report-level`, `cyclo-options` |
| `dangling-javadoc` | PMD DanglingJavadoc |  |  |  |
| `declaration-order` | DeclarationOrder |  |  | `ignore-constructors`, `ignore-modifiers` |
| `default-comes-last` | DefaultComesLast, PMD DefaultLabelNotLastInSwitch | yes |  | `skip-if-last-and-shared-with-case` |
| `design-for-extension` | DesignForExtension |  |  | `ignored-annotations`, `required-javadoc-phrase` |
| `detached-test-case` | PMD DetachedTestCase |  |  |  |
| `do-not-call-garbage-collection-explicitly` | PMD DoNotCallGarbageCollectionExplicitly |  |  |  |
| `do-not-extend-java-lang-error` | PMD DoNotExtendJavaLangError |  |  |  |
| `do-not-extend-java-lang-throwable` | PMD DoNotExtendJavaLangThrowable |  |  |  |
| `do-not-throw-exception-in-finally` | PMD DoNotThrowExceptionInFinally |  |  |  |
| `dont-call-thread-run` | PMD DontCallThreadRun |  |  |  |
| `dont-use-float-type-for-loop-indices` | PMD DontUseFloatTypeForLoopIndices |  |  |  |
| `double-brace-initialization` | PMD DoubleBraceInitialization |  |  |  |
| `double-checked-locking` | PMD DoubleCheckedLocking |  |  |  |
| `empty-block` | EmptyBlock | yes |  | `option`, `tokens` |
| `empty-catch-block` | EmptyCatchBlock, PMD EmptyCatchBlock | yes |  | `exception-variable-name`, `comment-format` |
| `empty-control-statement` | PMD EmptyControlStatement |  |  | `allow-commented-blocks` |
| `empty-finalizer` | PMD EmptyFinalizer |  |  |  |
| `empty-for-initializer-pad` | EmptyForInitializerPad |  | yes | `option` |
| `empty-for-iterator-pad` | EmptyForIteratorPad |  | yes | `option` |
| `empty-line-separator` | EmptyLineSeparator |  | yes | `allow-multiple-empty-lines`, `allow-multiple-empty-lines-inside-class-members`, `allow-no-empty-line-between-fields`, `tokens` |
| `empty-method-in-abstract-class-should-be-abstract` | PMD EmptyMethodInAbstractClassShouldBeAbstract |  |  |  |
| `empty-statement` | EmptyStatement | yes | yes |  |
| `equals-avoid-null` | EqualsAvoidNull |  | yes | `ignore-equals-ignore-case` |
| `equals-hash-code` | EqualsHashCode | yes |  |  |
| `equals-null` | PMD EqualsNull |  |  |  |
| `excessive-imports` | PMD ExcessiveImports |  |  | `minimum` |
| `excessive-parameter-list` | PMD ExcessiveParameterList |  |  | `minimum` |
| `excessive-public-count` | PMD ExcessivePublicCount |  |  | `minimum` |
| `executable-statement-count` | ExecutableStatementCount |  |  | `max`, `tokens` |
| `explicit-initialization` | ExplicitInitialization | yes | yes | `only-object-references` |
| `extends-object` | PMD ExtendsObject |  |  |  |
| `fall-through` | FallThrough, PMD ImplicitSwitchFallThrough | yes |  | `relief-pattern`, `check-last-case-group` |
| `field-declarations-should-be-at-start-of-class` | PMD FieldDeclarationsShouldBeAtStartOfClass |  |  | `ignore-anonymous-class-declarations`, `ignore-interface-declarations`, `ignore-enum-declarations` |
| `field-naming-conventions` | PMD FieldNamingConventions |  |  | `public-constant-pattern`, `constant-pattern`, `enum-constant-pattern`, `final-field-pattern`, `static-field-pattern`, `default-field-pattern`, `exclusions` |
| `file-length` | FileLength |  |  | `max` |
| `file-tab-character` | FileTabCharacter |  |  | `each-line` |
| `final-class` | FinalClass | yes |  |  |
| `final-field-could-be-static` | PMD FinalFieldCouldBeStatic |  |  |  |
| `final-local-variable` | FinalLocalVariable |  |  | `validate-enhanced-for-loop-variable`, `validate-unnamed-variables`, `tokens` |
| `final-parameter-in-abstract-method` | PMD FinalParameterInAbstractMethod |  |  |  |
| `final-parameters` | FinalParameters |  | yes | `ignore-primitive-types`, `ignore-unnamed-parameters`, `tokens` |
| `finalize-does-not-call-super-finalize` | PMD FinalizeDoesNotCallSuperFinalize |  |  |  |
| `finalize-only-calls-super-finalize` | PMD FinalizeOnlyCallsSuperFinalize |  |  |  |
| `finalize-overloaded` | PMD FinalizeOverloaded |  |  |  |
| `finalize-should-be-protected` | PMD FinalizeShouldBeProtected |  |  |  |
| `for-loop-can-be-foreach` | PMD ForLoopCanBeForeach |  |  |  |
| `for-loop-should-be-while-loop` | PMD ForLoopShouldBeWhileLoop |  |  |  |
| `for-loop-variable-count` | PMD ForLoopVariableCount |  |  | `maximum-variables` |
| `formal-parameter-naming-conventions` | PMD FormalParameterNamingConventions |  |  | `method-parameter-pattern`, `final-method-parameter-pattern`, `lambda-parameter-pattern`, `explicit-lambda-parameter-pattern` |
| `generic-whitespace` | GenericWhitespace |  | yes |  |
| `google-method-name` | GoogleMethodName |  |  |  |
| `google-non-constant-field-name` | GoogleNonConstantFieldName |  |  |  |
| `google-right-curly` | GoogleRightCurly |  | yes |  |
| `hard-coded-crypto-key` | PMD HardCodedCryptoKey |  |  |  |
| `header` | Header | yes |  | `header`, `ignore-lines` |
| `hex-literal-case` | HexLiteralCase |  |  |  |
| `hidden-field` | HiddenField |  |  | `tokens`, `ignore-constructor-parameter`, `ignore-setter`, `setter-can-return-its-class`, `ignore-abstract-methods`, `ignore-format` |
| `hide-utility-class-constructor` | HideUtilityClassConstructor | yes |  | `ignore-annotated-by` |
| `idempotent-operations` | PMD IdempotentOperations |  |  |  |
| `identical-catch-branches` | PMD IdenticalCatchBranches |  |  |  |
| `illegal-catch` | IllegalCatch |  |  | `illegal-class-names` |
| `illegal-identifier-name` | IllegalIdentifierName |  |  | `format`, `tokens` |
| `illegal-import` | IllegalImport | yes |  | `packages`, `classes`, `regexp` |
| `illegal-instantiation` | IllegalInstantiation |  |  | `classes` |
| `illegal-throws` | IllegalThrows |  |  | `illegal-class-names`, `ignored-method-names`, `ignore-overridden-methods` |
| `illegal-token` | IllegalToken |  |  | `tokens` |
| `illegal-token-text` | IllegalTokenText |  |  | `tokens`, `format`, `ignore-case`, `message` |
| `illegal-type` | IllegalType |  |  | `tokens`, `illegal-class-names`, `ignored-method-names`, `member-modifiers`, `validate-abstract-class-names`, `illegal-abstract-class-name-format`, `legal-abstract-class-names` |
| `import-control` | ImportControl |  |  | `file`, `path` |
| `import-order` | ImportOrder |  | yes | `option`, `groups`, `ordered`, `separated`, `separated-static-groups`, `case-sensitive`, `static-groups`, `sort-static-imports-alphabetically`, `use-container-ordering-for-static` |
| `indentation` | Indentation |  | yes | `basic-offset`, `brace-adjustment`, `case-indent`, `throws-indent`, `array-init-indent`, `line-wrapping-indentation`, `force-strict-condition`, `tab-width` |
| `inefficient-empty-string-check` | PMD InefficientEmptyStringCheck |  |  |  |
| `inefficient-string-buffering` | PMD InefficientStringBuffering |  |  |  |
| `inner-assignment` | InnerAssignment | yes |  |  |
| `inner-type-last` | InnerTypeLast |  |  |  |
| `insecure-crypto-iv` | PMD InsecureCryptoIv |  |  |  |
| `instantiable-utility-class` | PMD InstantiableUtilityClass |  |  |  |
| `instantiation-to-get-class` | PMD InstantiationToGetClass |  |  |  |
| `insufficient-string-buffer-declaration` | PMD InsufficientStringBufferDeclaration |  |  |  |
| `interface-is-type` | InterfaceIsType |  |  | `allow-marker-interfaces` |
| `interface-member-implied-modifier` | InterfaceMemberImpliedModifier |  |  | `violate-implied-public-field`, `violate-implied-static-field`, `violate-implied-final-field`, `violate-implied-public-method`, `violate-implied-abstract-method`, `violate-implied-public-nested`, `violate-implied-static-nested` |
| `interface-type-parameter-name` | InterfaceTypeParameterName |  |  | `format` |
| `invalid-javadoc-position` | InvalidJavadocPosition | yes |  |  |
| `java-ncss` | JavaNCSS |  |  | `method-maximum`, `class-maximum`, `record-maximum`, `file-maximum` |
| `javadoc-block-tag-location` | JavadocBlockTagLocation |  |  | `tags` |
| `javadoc-content-location` | JavadocContentLocation |  |  | `location` |
| `javadoc-leading-asterisk-align` | JavadocLeadingAsteriskAlign |  |  | `indentation` |
| `javadoc-method` | JavadocMethod |  |  | `tokens`, `access-modifiers`, `allowed-annotations`, `allow-missing-param-tags`, `allow-missing-return-tag`, `allow-inline-return`, `validate-throws` |
| `javadoc-missing-leading-asterisk` | JavadocMissingLeadingAsterisk |  | yes |  |
| `javadoc-missing-whitespace-after-asterisk` | JavadocMissingWhitespaceAfterAsterisk |  | yes |  |
| `javadoc-package` | JavadocPackage |  |  | `allow-legacy` |
| `javadoc-paragraph` | JavadocParagraph |  | yes | `allow-newline-paragraph` |
| `javadoc-tag-continuation-indentation` | JavadocTagContinuationIndentation |  |  | `offset` |
| `javadoc-type` | JavadocType |  |  | `tokens`, `scope`, `exclude-scope`, `author-format`, `version-format`, `allow-missing-param-tags`, `allow-unknown-tags`, `allowed-annotations` |
| `javadoc-variable` | JavadocVariable |  |  | `tokens`, `access-modifiers`, `ignore-name-pattern` |
| `jumbled-incrementer` | PMD JumbledIncrementer |  |  |  |
| `junit-jupiter-test-no-private-modifier` | PMD JUnitJupiterTestNoPrivateModifier |  |  |  |
| `junit-jupiter-test-should-be-package-private` | PMD JUnitJupiterTestShouldBePackagePrivate |  |  |  |
| `junit-suites-should-use-suite-annotation` | PMD JUnit4SuitesShouldUseSuiteAnnotation |  |  |  |
| `junit-use-expected` | PMD JUnitUseExpected |  |  |  |
| `labeled-statement` | PMD LabeledStatement |  |  | `allow-loops` |
| `lambda-body-length` | LambdaBodyLength |  |  | `max` |
| `lambda-parameter-name` | LambdaParameterName | yes |  | `format` |
| `left-curly` | LeftCurly |  | yes | `ignore-enums`, `option`, `tokens` |
| `line-length` | LineLength |  |  | `max`, `ignore-pattern`, `tab-width` |
| `linguistic-naming` | PMD LinguisticNaming |  |  | `ignored-annotations`, `check-boolean-method`, `check-getters`, `check-setters`, `check-prefixed-transform-methods`, `check-transform-methods`, `boolean-method-prefixes`, `transform-method-names`, `check-fields`, `check-variables`, `boolean-field-prefixes` |
| `literals-first-in-comparisons` | PMD LiteralsFirstInComparisons |  |  |  |
| `local-final-variable-name` | LocalFinalVariableName | yes |  | `format`, `tokens` |
| `local-variable-could-be-final` | PMD LocalVariableCouldBeFinal |  |  | `ignore-for-each-decl` |
| `local-variable-name` | LocalVariableName | yes |  | `format`, `allow-one-char-var-in-for-loop` |
| `local-variable-naming-conventions` | PMD LocalVariableNamingConventions |  |  | `local-var-pattern`, `final-var-pattern`, `catch-parameter-pattern` |
| `logic-inversion` | PMD LogicInversion |  |  |  |
| `long-variable` | PMD LongVariable |  |  | `minimum` |
| `loose-coupling` | PMD LooseCoupling |  |  | `allowed-types` |
| `magic-number` | MagicNumber |  |  | `tokens`, `constant-waiver-parent-token`, `ignore-numbers`, `ignore-hash-code-method`, `ignore-annotation`, `ignore-field-declaration`, `ignore-annotation-element-defaults` |
| `member-name` | MemberName | yes |  | `format`, `apply-to-public`, `apply-to-protected`, `apply-to-package`, `apply-to-private` |
| `method-argument-could-be-final` | PMD MethodArgumentCouldBeFinal |  |  |  |
| `method-count` | MethodCount |  |  | `tokens`, `max-total`, `max-private`, `max-package`, `max-protected`, `max-public` |
| `method-length` | MethodLength |  |  | `tokens`, `max`, `count-empty` |
| `method-name` | MethodName |  |  | `format`, `allow-class-name`, `apply-to-public`, `apply-to-protected`, `apply-to-package`, `apply-to-private` |
| `method-naming-conventions` | PMD MethodNamingConventions |  |  | `method-pattern`, `static-pattern`, `native-pattern`, `test-case-pattern`, `junit-test-pattern`, `jupiter-test-pattern` |
| `method-param-pad` | MethodParamPad |  | yes | `allow-line-breaks`, `option`, `tokens` |
| `method-returns-internal-array` | PMD MethodReturnsInternalArray |  |  |  |
| `method-type-parameter-name` | MethodTypeParameterName |  |  | `format` |
| `method-with-same-name-as-enclosing-class` | PMD MethodWithSameNameAsEnclosingClass |  |  |  |
| `misplaced-null-check` | PMD MisplacedNullCheck |  |  |  |
| `missing-ctor` | MissingCtor |  |  |  |
| `missing-deprecated` | MissingDeprecated | yes |  |  |
| `missing-javadoc-method` | MissingJavadocMethod |  |  | `tokens`, `scope`, `exclude-scope`, `min-line-count`, `allowed-annotations`, `allow-missing-property-javadoc`, `ignore-method-names-regex` |
| `missing-javadoc-package` | MissingJavadocPackage |  |  |  |
| `missing-javadoc-type` | MissingJavadocType |  |  | `tokens`, `scope`, `exclude-scope`, `skip-annotations` |
| `missing-override` | MissingOverride | yes |  | `java-five-compatibility` |
| `missing-static-method-in-non-instantiatable-class` | PMD MissingStaticMethodInNonInstantiatableClass |  |  | `annotations` |
| `missing-switch-default` | MissingSwitchDefault | yes |  |  |
| `modified-control-variable` | ModifiedControlVariable |  |  | `skip-enhanced-for-loop-variable` |
| `modifier-order` | ModifierOrder | yes | yes | `modifiers-order` |
| `multiline-comment-leading-asterisk-presence` | MultilineCommentLeadingAsteriskPresence |  |  |  |
| `multiple-string-literals` | MultipleStringLiterals |  |  | `allowed-duplicates`, `ignore-strings-regexp`, `ignore-occurrence-context` |
| `multiple-variable-declarations` | MultipleVariableDeclarations | yes |  |  |
| `mutable-exception` | MutableException |  |  | `format`, `extended-class-name-format` |
| `mutable-static-state` | PMD MutableStaticState |  |  |  |
| `ncss-count` | PMD NcssCount |  |  | `method-report-level`, `class-report-level`, `ncss-options` |
| `need-braces` | NeedBraces, PMD ControlStatementBraces | yes | yes | `allow-single-line-statement`, `allow-empty-loop-body`, `tokens` |
| `nested-for-depth` | NestedForDepth |  |  | `max` |
| `nested-if-depth` | NestedIfDepth |  |  | `max` |
| `nested-try-depth` | NestedTryDepth |  |  | `max` |
| `newline-at-end-of-file` | NewlineAtEndOfFile | yes | yes | `line-separator` |
| `no-array-trailing-comma` | NoArrayTrailingComma |  |  |  |
| `no-clone` | NoClone |  |  |  |
| `no-code-in-file` | NoCodeInFile |  |  |  |
| `no-enum-trailing-comma` | NoEnumTrailingComma |  |  |  |
| `no-finalizer` | NoFinalizer | yes |  |  |
| `no-line-wrap` | NoLineWrap |  | yes | `skip-annotations`, `tokens` |
| `no-package` | PMD NoPackage |  |  |  |
| `no-whitespace-after` | NoWhitespaceAfter |  | yes | `allow-line-breaks`, `tokens` |
| `no-whitespace-before` | NoWhitespaceBefore |  | yes | `allow-line-breaks`, `tokens` |
| `no-whitespace-before-case-default-colon` | NoWhitespaceBeforeCaseDefaultColon |  | yes |  |
| `non-empty-atclause-description` | NonEmptyAtclauseDescription |  |  | `javadoc-tokens` |
| `non-exhaustive-switch` | PMD NonExhaustiveSwitch |  |  |  |
| `non-static-initializer` | PMD NonStaticInitializer |  |  |  |
| `non-thread-safe-singleton` | PMD NonThreadSafeSingleton |  |  | `check-non-static-fields` |
| `npath-complexity` | NPathComplexity |  |  | `max` |
| `npath-complexity-pmd` | PMD NPathComplexity |  |  | `report-level` |
| `null-assignment` | PMD NullAssignment |  |  |  |
| `one-declaration-per-line` | PMD OneDeclarationPerLine |  |  | `strict-mode` |
| `one-statement-per-line` | OneStatementPerLine | yes |  | `treat-try-resources-as-statement` |
| `one-top-level-class` | OneTopLevelClass | yes |  |  |
| `only-one-return` | PMD OnlyOneReturn |  |  | `ignored-method-names`, `allow-guard-ifs` |
| `operator-wrap` | OperatorWrap |  | yes | `option`, `tokens` |
| `optimizable-to-array-call` | PMD OptimizableToArrayCall |  |  |  |
| `outer-type-filename` | OuterTypeFilename | yes |  |  |
| `outer-type-number` | OuterTypeNumber |  |  | `max` |
| `overload-methods-declaration-order` | OverloadMethodsDeclarationOrder |  |  | `order-by-increasing-parameter-count` |
| `override-both-equals-and-hashcode` | PMD OverrideBothEqualsAndHashcode |  |  |  |
| `overriding-thread-run` | PMD OverridingThreadRun |  |  |  |
| `package-annotation` | PackageAnnotation |  |  |  |
| `package-declaration` | PackageDeclaration |  |  | `match-directory-structure` |
| `package-name` | PackageName | yes |  | `format` |
| `parameter-assignment` | ParameterAssignment |  |  |  |
| `parameter-name` | ParameterName | yes |  | `format`, `access-modifiers`, `ignore-overridden` |
| `parameter-number` | ParameterNumber |  |  | `tokens`, `ignore-annotated-by`, `max`, `ignore-overridden-methods` |
| `paren-pad` | ParenPad |  | yes | `option`, `tokens` |
| `pattern-variable-assignment` | PatternVariableAssignment |  |  |  |
| `pattern-variable-name` | PatternVariableName | yes |  | `format` |
| `primitive-wrapper-instantiation` | PMD PrimitiveWrapperInstantiation |  |  |  |
| `proper-clone-implementation` | PMD ProperCloneImplementation |  |  |  |
| `protected-member-in-final-class` | PMD ProtectedMemberInFinalClass |  |  |  |
| `public-member-in-non-public-type` | PMD PublicMemberInNonPublicType |  |  |  |
| `record-component-name` | RecordComponentName | yes |  | `format` |
| `record-component-number` | RecordComponentNumber |  |  | `max`, `access-modifiers` |
| `record-type-parameter-name` | RecordTypeParameterName |  |  | `format` |
| `redundant-field-initializer` | PMD RedundantFieldInitializer |  | yes |  |
| `redundant-import` | RedundantImport | yes | yes |  |
| `redundant-modifier` | RedundantModifier | yes | yes | `jdk-version`, `tokens` |
| `regexp` | Regexp |  |  | `format`, `message`, `illegal-pattern`, `duplicate-limit`, `error-limit`, `ignore-comments` |
| `regexp-header` | RegexpHeader | yes |  | `header`, `multi-lines` |
| `regexp-multiline` | RegexpMultiline | yes |  | `format`, `message`, `ignore-case`, `minimum`, `maximum`, `match-across-lines` |
| `regexp-on-filename` | RegexpOnFilename |  |  | `folder-pattern`, `file-name-pattern`, `match`, `ignore-file-name-extensions` |
| `regexp-singleline` | RegexpSingleline | yes |  | `format`, `message`, `ignore-case`, `maximum`, `minimum`, `ignore-comments` |
| `regexp-singleline-java` | RegexpSinglelineJava | yes |  | `format`, `message`, `ignore-case`, `maximum`, `minimum`, `ignore-comments` |
| `replace-hashtable-with-map` | PMD ReplaceHashtableWithMap |  |  |  |
| `replace-java-util-calendar` | PMD ReplaceJavaUtilCalendar |  |  |  |
| `replace-java-util-date` | PMD ReplaceJavaUtilDate |  |  |  |
| `replace-java-util-vector` | PMD ReplaceJavaUtilVector |  |  |  |
| `require-empty-line-before-block-tag-group` | RequireEmptyLineBeforeBlockTagGroup |  | yes |  |
| `return-count` | ReturnCount |  |  | `max`, `max-for-void`, `format`, `tokens` |
| `return-empty-collection-rather-than-null` | PMD ReturnEmptyCollectionRatherThanNull |  |  |  |
| `return-from-finally-block` | PMD ReturnFromFinallyBlock |  |  |  |
| `right-curly` | RightCurly |  | yes | `option`, `tokens` |
| `sealed-should-have-permits-list` | SealedShouldHavePermitsList |  |  |  |
| `separator-wrap` | SeparatorWrap |  | yes | `option`, `tokens` |
| `short-class-name` | PMD ShortClassName |  |  | `minimum` |
| `short-method-name` | PMD ShortMethodName |  |  | `minimum` |
| `short-variable` | PMD ShortVariable |  |  | `minimum` |
| `signature-declare-throws-exception` | PMD SignatureDeclareThrowsException |  |  | `ignore-junit-completely` |
| `simple-date-format-needs-locale` | PMD SimpleDateFormatNeedsLocale |  |  |  |
| `simplified-ternary` | PMD SimplifiedTernary |  |  |  |
| `simplify-boolean-expression` | SimplifyBooleanExpression | yes |  |  |
| `simplify-boolean-return` | SimplifyBooleanReturn | yes |  |  |
| `simplify-boolean-returns` | PMD SimplifyBooleanReturns |  |  |  |
| `simplify-conditional` | PMD SimplifyConditional |  |  |  |
| `single-line-javadoc` | SingleLineJavadoc |  |  | `ignored-tags`, `ignore-inline-tags` |
| `single-method-singleton` | PMD SingleMethodSingleton |  |  |  |
| `single-space-separator` | SingleSpaceSeparator |  | yes | `validate-comments` |
| `singleton-class-returning-new-instance` | PMD SingletonClassReturningNewInstance |  |  |  |
| `static-variable-name` | StaticVariableName | yes |  | `format`, `apply-to-public`, `apply-to-protected`, `apply-to-package`, `apply-to-private` |
| `string-instantiation` | PMD StringInstantiation |  |  |  |
| `string-literal-equality` | StringLiteralEquality | yes |  |  |
| `string-to-string` | PMD StringToString |  |  |  |
| `summary-javadoc` | SummaryJavadoc |  |  | `forbidden-summary-fragments`, `period` |
| `super-clone` | SuperClone | yes |  |  |
| `super-finalize` | SuperFinalize | yes |  |  |
| `suppress-warnings` | SuppressWarnings |  |  | `format`, `tokens` |
| `suspicious-equals-method-name` | PMD SuspiciousEqualsMethodName |  |  |  |
| `suspicious-hashcode-method-name` | PMD SuspiciousHashcodeMethodName |  |  |  |
| `suspicious-octal-escape` | PMD SuspiciousOctalEscape |  |  |  |
| `switch-density` | PMD SwitchDensity |  |  | `minimum` |
| `system-println` | PMD SystemPrintln |  |  |  |
| `test-class-without-test-cases` | PMD TestClassWithoutTestCases |  |  | `test-class-pattern` |
| `text-block-google-style-formatting` | TextBlockGoogleStyleFormatting |  | yes |  |
| `throws-count` | ThrowsCount |  |  | `max`, `ignore-private-methods` |
| `todo-comment` | TodoComment |  |  | `format` |
| `too-few-branches-for-switch` | PMD TooFewBranchesForSwitch |  |  | `minimum-number-case-for-a-switch` |
| `too-many-fields` | PMD TooManyFields |  |  | `maxfields` |
| `too-many-methods` | PMD TooManyMethods |  |  | `maxmethods` |
| `too-many-static-imports` | PMD TooManyStaticImports |  |  | `maximum-static-imports` |
| `trailing-comment` | TrailingComment |  |  | `format`, `legal-comment` |
| `type-name` | TypeName | yes |  | `format`, `apply-to-public`, `apply-to-protected`, `apply-to-package`, `apply-to-private`, `tokens` |
| `type-name-mismatch` | PMD TypeNameMismatch |  |  |  |
| `type-parameter-naming-conventions` | PMD TypeParameterNamingConventions |  |  | `type-parameter-name-pattern` |
| `typecast-paren-pad` | TypecastParenPad |  | yes | `option` |
| `uncommented-empty-constructor` | PMD UncommentedEmptyConstructor |  |  |  |
| `uncommented-empty-method-body` | PMD UncommentedEmptyMethodBody |  |  |  |
| `uncommented-main` | UncommentedMain |  |  | `excluded-classes` |
| `unconditional-if-statement` | PMD UnconditionalIfStatement |  |  |  |
| `unit-test-contains-too-many-asserts` | PMD UnitTestContainsTooManyAsserts |  |  | `maximum-asserts`, `extra-assert-method-names` |
| `unit-test-should-include-assert` | PMD UnitTestShouldIncludeAssert |  |  | `extra-assert-method-names` |
| `unit-test-should-use-test-annotation` | PMD UnitTestShouldUseTestAnnotation |  |  | `test-class-pattern` |
| `unnecessary-annotation-value-element` | PMD UnnecessaryAnnotationValueElement |  |  |  |
| `unnecessary-block` | PMD UnnecessaryBlock |  |  |  |
| `unnecessary-boolean-assertion` | PMD UnnecessaryBooleanAssertion |  |  |  |
| `unnecessary-constructor` | PMD UnnecessaryConstructor |  |  | `ignored-annotations` |
| `unnecessary-conversion-temporary` | PMD UnnecessaryConversionTemporary |  |  |  |
| `unnecessary-fully-qualified-name` | PMD UnnecessaryFullyQualifiedName |  |  | `report-static-methods`, `report-static-fields` |
| `unnecessary-import` | PMD UnnecessaryImport |  | yes |  |
| `unnecessary-modifier` | PMD UnnecessaryModifier |  |  |  |
| `unnecessary-parentheses` | UnnecessaryParentheses |  | yes | `tokens` |
| `unnecessary-return` | PMD UnnecessaryReturn |  |  |  |
| `unnecessary-semicolon` | PMD UnnecessarySemicolon |  |  |  |
| `unnecessary-semicolon-after-outer-type-declaration` | UnnecessarySemicolonAfterOuterTypeDeclaration |  |  | `tokens` |
| `unnecessary-semicolon-after-type-member-declaration` | UnnecessarySemicolonAfterTypeMemberDeclaration |  |  | `tokens` |
| `unnecessary-semicolon-in-enumeration` | UnnecessarySemicolonInEnumeration |  |  |  |
| `unnecessary-semicolon-in-try-with-resources` | UnnecessarySemicolonInTryWithResources |  |  | `allow-when-no-brace-after-semicolon` |
| `unused-catch-parameter-should-be-unnamed` | UnusedCatchParameterShouldBeUnnamed |  |  |  |
| `unused-formal-parameter` | PMD UnusedFormalParameter |  |  | `check-all` |
| `unused-imports` | UnusedImports | yes | yes | `process-javadoc` |
| `unused-lambda-parameter-should-be-unnamed` | UnusedLambdaParameterShouldBeUnnamed |  |  |  |
| `unused-local-variable` | UnusedLocalVariable, PMD UnusedLocalVariable |  |  | `ignored-names`, `allow-unnamed-variables`, `respect-suppress-warnings`, `check-resources`, `compound-assignment-is-use` |
| `unused-null-check-in-equals` | PMD UnusedNullCheckInEquals |  |  |  |
| `unused-private-field` | PMD UnusedPrivateField |  |  | `ignored-field-names`, `report-for-annotations` |
| `unused-private-method` | PMD UnusedPrivateMethod |  |  | `ignored-annotations` |
| `upper-ell` | UpperEll | yes | yes |  |
| `use-arrays-as-list` | PMD UseArraysAsList |  |  |  |
| `use-concurrent-hash-map` | PMD UseConcurrentHashMap |  |  |  |
| `use-equals-to-compare-strings` | PMD UseEqualsToCompareStrings |  |  |  |
| `use-index-of-char` | PMD UseIndexOfChar |  |  |  |
| `use-proper-class-loader` | PMD UseProperClassLoader |  |  |  |
| `use-short-array-initializer` | PMD UseShortArrayInitializer |  |  |  |
| `use-standard-charsets` | PMD UseStandardCharsets |  |  |  |
| `use-string-buffer-for-string-appends` | PMD UseStringBufferForStringAppends |  |  |  |
| `use-string-buffer-length` | PMD UseStringBufferLength |  |  |  |
| `use-underscores-in-numeric-literals` | PMD UseUnderscoresInNumericLiterals |  |  | `acceptable-decimal-length` |
| `use-varargs` | PMD UseVarargs |  |  |  |
| `useless-overriding-method` | PMD UselessOverridingMethod |  |  |  |
| `useless-parentheses` | PMD UselessParentheses |  |  | `ignore-clarifying`, `ignore-balancing` |
| `useless-qualified-this` | PMD UselessQualifiedThis |  |  |  |
| `useless-string-value-of` | PMD UselessStringValueOf |  |  |  |
| `variable-can-be-inlined` | PMD VariableCanBeInlined |  |  |  |
| `visibility-modifier` | VisibilityModifier |  |  | `package-allowed`, `protected-allowed`, `public-member-pattern`, `allow-public-final-fields`, `allow-public-immutable-fields`, `immutable-class-canonical-names`, `ignore-annotations` |
| `while-loop-with-literal-boolean` | PMD WhileLoopWithLiteralBoolean |  |  |  |
| `whitespace-after` | WhitespaceAfter |  | yes | `tokens` |
| `whitespace-around` | WhitespaceAround |  | yes | `allow-empty-catches`, `allow-empty-constructors`, `allow-empty-lambdas`, `allow-empty-loops`, `allow-empty-methods`, `allow-empty-switch-block-statements`, `allow-empty-types`, `ignore-enhanced-for-colon`, `tokens` |
| `whitespace-before-empty-body` | WhitespaceBeforeEmptyBody |  | yes | `tokens` |
| `wrong-test-annotation` | PMD WrongTestAnnotation |  |  |  |

## Development

Requires Rust 1.88 or newer. Scoring also needs JDK 21 or newer.

```bash
cargo test --workspace
cargo xtask score
```

### Layout

| Path | What |
|---|---|
| `crates/weavejig-syntax` | Lexer, parser and lossless syntax tree |
| `crates/weavejig-formatter` | Syntax tree → layout document → text |
| `crates/weavejig-linter` | Lint rules and fixes, one module per rule |
| `crates/weavejig` | The command-line binary, and as a library what it is made of: configuration, `migrate` |
| `xtask` | The scoring harness |
| `scoring.toml` | Pinned reference tools (google-java-format, Checkstyle, PMD) and corpus |
| `reference/` | The `javac` parse helper the harness runs |
| `corpus/smoke/` | A small in-repository corpus |
| `corpus/smoke/lint/` | Hand-written probes that trip every lint rule: `checks/`, `javadoc/` and `takeover/` for Checkstyle's, `pmd/` for PMD's |

### Scoring

`cargo xtask score` prints the scores from [Measuring progress](#measuring-progress). With no arguments it uses the smoke corpus in this repository, and measures whatever it has the references for; the parser score needs only a JDK.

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

Reference tool versions and corpus commits are pinned in [`scoring.toml`](scoring.toml); downloads go to `.weavejig/` and are checked against the pinned SHA-256. The harness looks for a JDK in `WEAVEJIG_JAVA_HOME`, `JAVA_HOME`, then `PATH`.

The `held-out` set is for measuring only. `cargo xtask score --set held-out` prints totals and never lists individual disagreements: do not inspect its files to fix a score.

The linter is scored rule by rule, and the table of rules is printed under the totals. To work on one rule:

```bash
cargo xtask score --set dev --part linter --rule magic-number --show 50
```

- Checkstyle and PMD are each run with exactly the checks WeaveJig mirrors, with default options (`xtask/src/lint_score.rs` lists the few properties set to match a WeaveJig default). Their output is kept in `.weavejig/cache/` and reused while the checks and the files stay the same; `--no-cache` runs them again.
- A diagnostic matches Checkstyle's if it starts on the same line. PMD often reports the same finding a line or two away, on the statement under an `if` where Checkstyle names the `if`, so a diagnostic matches PMD's if it covers the line PMD reports.
- The `Coverage` rows run Checkstyle's bundled `sun_checks` and `google_checks`, and PMD's `quickstart`, and count how many of their diagnostics come from checks with a rule. PMD rules that need the types of the whole program are counted apart, since WeaveJig does not analyse types. Under them, `--show` lists the checks without a rule, most frequent first: what to add next.
- The `Options` row is for what the first row cannot see: a rule under other options than its defaults. `xtask/src/variants.rs` lists settings of Checkstyle's checks, each a check with a property or two set to something that changes what real code is reported for. Checkstyle is run with each over a sample of the corpus, and WeaveJig with what `weavejig migrate` makes of the same module, so the row measures the options and their conversion together. Every property a rule takes over should be there at least once.
- The `Takeover` rows are for the codebases that name a `checkstyle-config` or a `pmd-ruleset` in `scoring.toml`. The reference is run with that configuration from the codebase's directory, as its build runs it, less the checks and properties that the reference version no longer has, which the row lists. WeaveJig is run with what `weavejig migrate` makes of the same file. `checkstyle-properties` are the properties the codebase's build sets for its configuration (`${importControlFile}`, say), given to both; `config_loc`, `basedir` and the properties of the codebase's `pom.xml` are found without being listed. A file counts if both report the same rules on the same lines, which for a project that passes its own checks mostly means nothing at all; the row also gives the diagnostics that match, and names the configuration's checks that have no rule.
- Since a project's own code says little about its configuration, each configuration has a second row, `on other code`: the same comparison over a sample of the other codebases, which the configuration was not written for and so has something to say about. Layout checks are left out there, and the score is the share of diagnostics that match. `--part takeover` runs these rows alone, and `--config <codebase>` only those of one codebase's configuration.
- The references' output is cached check by check, so a new rule costs one check over the corpus.

### Adding a lint rule

Rules are written from the reference tools' documentation and from what they are seen to do, not from their source.

1. Add a module in `crates/weavejig-linter/src/rules/` with a unit struct implementing `Rule` and a `static META`, built with `RuleMeta::new(id, summary)` and then `.checkstyle(..)` or `.pmd(..)`, `.fixable()`, `.opt_in()` and `.options(..)` as they apply. A rule mirrors both tools only where they agree; where they draw the line differently, each gets a rule, and the PMD one, opt-in, is named after PMD's rule in kebab case. `crate::ast` has helpers for reading the tree, `crate::javadoc` takes a Javadoc comment apart, `crate::scope` finds how a name is declared, and `crate::layout` has what the rules about layout share (the lines and columns of tokens, Checkstyle's names for them, edits that move whitespace); the rule's `Context` has the file's text, path and lines, its Javadoc comments, and the rule's options.
2. List it in `ALL` in `rules/mod.rs`, which is sorted by id.
3. Add code that trips the rule, and code that nearly does, to a probe in `corpus/smoke/lint/`. Where the documentation leaves a case open, running the reference tool on a probe settles it.
4. Run `cargo xtask score --part linter` and `cargo xtask score --set dev --part linter --rule <id>`, and compare with the reference until they agree.
5. Record what the probes now report (see `corpus/smoke/lint/README.md`), add the rule to the table above, and add cases to `crates/weavejig-linter/tests/rules.rs`, to the `tests/pmd_*.rs` file of its family, or to `tests/layout.rs` for a rule about layout, for its fix and options. For each option of a rule that mirrors a Checkstyle check, add a setting to `xtask/src/variants.rs`. For a fix, apply it to a copy of a dev codebase and run both tools on the result: they should agree on what is left, and the reference should still be able to read every comment.
6. If a Checkstyle property does not become the option of the same name in kebab case, or takes Checkstyle's token names, say so in the tables at the top of `crates/weavejig/src/migrate.rs`; for PMD properties, in `PMD_ALIASES` there. A rule that is a Checkstyle check only with other options than its defaults, as `unused-local-variable` is, names the check with `.checkstyle_configured(..)` and has those options in `checkstyle_options` there. A PMD rule that cannot be written without types goes in `PMD_TYPE_RULES` in `crates/weavejig-linter/src/lib.rs`, so that coverage and `migrate` can say so.

### Changing the formatter

Formatting rules live in `crates/weavejig-formatter/src/format.rs`; a node kind without a rule is laid out on one line by the spacing table in `spacing.rs`. Javadoc is reflowed in `javadoc.rs` and text blocks are re-indented in `textblock.rs`, both while printing, when the column they land on is known. Long string literals are split after layout, in `strings.rs`.

Where the documentation of google-java-format does not say what it does, find out by running it on a small probe, and keep the probe as a reference fixture. Fixtures in `crates/weavejig-formatter/tests/fixtures/` record current output so that changes show up in review; see the README there.
