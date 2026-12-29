# Output

`weavejig check` writes one line per problem. `--output-format` has the others:

| Format | For |
|---|---|
| `text` | people, and editors that read `file:line:column` |
| `summary` | seeing how many problems each rule finds, when choosing rules |
| `json` | [tools and coding agents](#json-output) |
| `github` | GitHub Actions, which shows the problems on the lines of a pull request |
| `sarif` | code scanning services |
| `checkstyle` | whatever reads the XML that Checkstyle writes |

## JSON output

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
