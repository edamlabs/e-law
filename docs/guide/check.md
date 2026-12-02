# Check and fix

```bash
law check [PATHS…]
```

With no path, the configured roots. Every file is parsed once and every engine runs on it; the project engines
(graph, ty, tach) run once over the whole tree.

## Reading a finding

```text
src/shop/providers/drivers/db.py:1:1: natures.provider-layout a provider sits in a capability folder: …
```

`path:line:column: rule message`. `law rule <id>` prints the rule whole: its message, scope, severity, fix and cases.

## Fixing

| Flag | Applies |
|---|---|
| `--fix` | the safe fixes: a rewrite that cannot change behaviour (respell a pragma, hoist a constant, sort a section) |
| `--fix --unsafe-fixes` | the unsafe ones too: moves and renames that rewrite every importer |
| `--fix-into[=DIR]` | every fix on a copy (`<root>_fixed`), checked again, the copy's result as the exit code |

A move rewrites the imports, the attribute chains, the patch strings and the lazy-export tables that name the module.
A rename (`symbolon.port-suffix`) writes the new class name in its module and in every import, attribute chain, annotation, dotted-path string and `__all__` entry that names it, and keeps an `as` alias.
A fix that cannot be made exactly is declined and reported, never half applied.

## Speed

```bash
law check --fast src/shop/cart.py
```

`--fast` runs the per-file engines and the tree only — no graph, ty or tach: what an edit hook runs, in milliseconds.
`-v` prints each phase's time and what the engines judged.

## Output

```bash
law check --output-format json      # the report: run, findings, summary
law check --output-format sarif     # for code scanning
law check --output-format md        # a summary by set, law and rule
law report saved.json --format md   # a saved JSON report, in another format
```

## Exit codes

| Code | When |
|---|---|
| `0` | no finding of severity error (warnings may remain) |
| `1` | a finding of severity error |
| `2` | a fault: a configuration that does not load, an engine missing, a path outside the root |

`--exit-zero` exits 0 whatever is found; `--error-on-warning` exits 1 on any finding.
