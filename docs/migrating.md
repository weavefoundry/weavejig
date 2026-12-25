# Coming from other tools

```bash
weavejig migrate config/checkstyle.xml --output weavejig.toml
weavejig migrate checkstyle.xml pmd-ruleset.xml   # both, into one configuration
weavejig migrate checkstyle.xml --property config_loc=config/checkstyle   # what the build sets for `${config_loc}`
```

- Each Checkstyle module that names a check with a rule becomes a selected rule, and its properties the rule's options, `tokens` included: the kinds of token a check is limited to become the kinds of declaration or statement the rule is. A check that is configured several times becomes a rule that runs several times.
- A module's `severity`, its `id` and its custom messages carry over, and so does the severity of the `Checker`. A module with severity `ignore` is left out.
- `${name}` in a value is replaced by the property of that name, given with `--property` as Maven and Gradle give Checkstyle theirs. `${config_loc}` is the directory of the configuration unless it is given. A value that still refers to a property takes the `default` the configuration has for it, or is taken as written, with a note.
- A `SuppressionFilter`'s file is read, and its entries become `[[lint.suppressions]]`, those by `id` too. `SuppressionCommentFilter`, `SuppressWithNearbyCommentFilter` and the two filters that read plain text become `[[lint.suppression-comments]]`. `@SuppressWarnings` and, where no filter says otherwise, `CHECKSTYLE:OFF` comments work without being asked for.
- Files a check reads are read too: a `Header`'s `headerFile` becomes the rule's `header` (and a `MultiFileRegexpHeader`'s `headerFiles` its `headers`), and `ImportControl`'s file is used as it is, by `import-control`.
- Checks about layout (indentation, whitespace, where lines wrap and braces go, blank lines, the order of imports) carry over like the rest, with their options and tokens, so a project keeps the style it has: `check --fix` then puts code into that style. A project that takes up `weavejig format` instead can drop them.
- A PMD ruleset's references to rules, or to whole categories with exclusions, select the rules that mirror them, and the properties of a rule become its options. Patterns are anchored, since PMD matches whole names. A rule that also mirrors a Checkstyle check keeps PMD's defaults: they are written out where they differ. Rules under the names they had before PMD 7 are found too.
- Where Checkstyle and PMD draw a line differently, as `EmptyBlock` and `EmptyControlStatement` do, each has a rule of its own, and the PMD one is named after PMD's: `empty-control-statement`.
- Where the name PMD's rule would have is taken by Checkstyle's, PMD's has `-pmd` after it: `modifier-order-pmd`, `cyclomatic-complexity-pmd`, `npath-complexity-pmd`.
- Checkstyle's `UnusedLocalVariable` becomes `unused-local-variable`, which mirrors PMD's rule of that name, with the options that make it Checkstyle's: no names and no `@SuppressWarnings("unused")` excuse a variable, the resources of a `try` are left alone, and `x += 1` uses `x`.
- What has no counterpart is listed on standard error, one note each: checks without a rule, checks of files that are not Java, PMD rules that need the types of the whole program, properties without an option, suppressions by line or by message. Nothing is dropped silently.

The result selects exactly the rules the configuration asked for, so it is also where to see what WeaveJig would not check that the other tool did.

## From google-java-format

There is nothing to convert: `weavejig format` writes what google-java-format does, and `[format] style = "aosp"` what its `--aosp` does. When a codebase is formatted for the first time, run `weavejig format` twice before turning on `format --check`: like google-java-format, it still changes a few files the second time, and none after that. [Scoring](scoring.md) says where the two differ.
