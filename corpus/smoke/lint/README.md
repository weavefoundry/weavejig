# Lint probes

Hand-written Java that breaks each lint rule, and comes close to breaking it,
in as many ways as could be thought of. The files are scored like the rest of
the smoke corpus (`cargo xtask score`), which compares what WeaveJig reports
for them with what Checkstyle and PMD report.

The two directories hold the probes of the rules that came later:

- `javadoc/` is for the rules about Javadoc comments. Many of its files are
  a class with one field per case, each under a comment that is the case.
  `Malformed.java`, `Angles.java` and `Attributes.java` are comments that
  Checkstyle cannot take apart and so reports nothing for; they check that
  WeaveJig leaves the same ones alone.
- `checks/` is for the other rules written after the first probes.

Neither has a `package-info.java`, which is what trips `javadoc-package`, and
`NoPackage.java` declares no package, for `package-declaration`.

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

Eleven of the probes in the two directories are also where the formatter's
output is not yet google-java-format's, mostly in how it reflows Javadoc
that is malformed or oddly laid out. `cargo xtask score --show 20` lists
them.
