# A rule, whole

A catalog is a directory:

```text
catalog/python/eager/
  catalog.toml        # name, version, description, language, sets, require-cases, prose
  rules/*.yml         # the rules, one YAML list a file
  profiles/*.yml      # the kinds of entity the rules judge
```

```toml
# catalog.toml
name = "eager"
version = "0.3.0"
description = "The EAGER law for Python"
language = "python"            # or "rust": an engine that cannot read it refuses the rule at load
require-cases = true           # a rule without a passing and a breaking case does not load
sets = ["OST", "NATURES", "LEXIS"]   # the registry: a rule tagged with any other set does not load

[[prose]]                      # what stays prose: the law no engine can check, said once
tags = {law = "10", set = "PHRONESIS", principle = "Economical"}
text = "whether a module nothing imports is dead is read, never inferred"
```

## The rule

```yaml
- id: lexis.no-elif                      # <namespace>.<name>, lowercase
  formerly: [elif]                       # former ids: a pragma naming one is respelled by --fix
  message: "if/elif is a decision table nobody wrote down: typed dispatch, a frozen mapping or match-case"
  tags: {law: "5", set: LEXIS, principle: Expressive}   # any keys; selectors read them (law=5)
  scope:
    include: ["src/**/*.py"]             # absent: every file of the catalog's language
    exclude: ["**/tests/**"]
  severity: error                        # or warning
  check:                                 # the engine and its spec
    engine: pattern
    rule: {kind: elif_clause}
  fix: {safety: none, reason: "which dispatch fits is the author's design"}   # or {safety: safe|unsafe}
  cases:
    valid:
      - "match kind:\n    case 1: ...\n"
    invalid:
      - path: src/pkg/a.py
        code: "if a:\n    pass\nelif b:\n    pass\n"
```

## Cases

Every rule carries the code it lets pass and the code it breaks on; `law test` runs them as a project would.

| Form | When |
|---|---|
| `"code"` | one file at the scope's sample path |
| `{path, code}` | one file at a path (a scope that reads where a file sits) |
| `{files: {path: code, …}}` | a tree (tree, graph, parity, dotenv, entity rules) |
| `fixed: [{code, expect}]` | a fixing rule's before and after; the fix must reach `expect` exactly |

```bash
law test --catalog mine/                 # every rule, every case
law rule lexis.no-elif --catalog mine/   # one rule as the engine reads it
```

## Fix policy

| `safety` | Means | Applied by |
|---|---|---|
| `safe` | cannot change behaviour | `--fix` |
| `unsafe` | changes code others read (a move, a rename) | `--fix --unsafe-fixes` |
| `none` | the remedy is design; its `reason` says why | never |

A rule that promises a fix its engine does not write — or writes one it does not promise — does not load.
