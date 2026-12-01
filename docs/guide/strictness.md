# Strictness and exceptions

A project adopts e-law at its own pace. Five tools, from the broadest to the narrowest.

## Levels, as ty does it

```toml
[tool.law.rules]
"ALL" = "warn"                # every finding a warning: report, never block
"natures.*" = "error"         # the most specific selector wins: an id, then a glob, then a tag, then ALL
"lexis.no-loop" = "ignore"    # not run
```

```bash
law check --warn 'natures.*' --error ost.no-init
```

Every report says what was changed: `Severity changed: natures.* → error.`

## A dated adoption

```toml
[tool.law]
adopt = { until = "2026-12-31", rules = ["natures.*"] }
```

Until that day, `law.pragma` and the rules named are warnings, and every pragma silences its line, licensed or not —
so a project wires `law check` into CI before every pragma is licensed. After it, they are errors again.

## Per-file ignores, as ruff spells them

```toml
[tool.law.per-file-ignores]
"src/shop/__init__.py" = ["ost.no-init"]      # a library's public surface
"src/*/generated/**" = ["lexis.*", "ost.*"]
```

## Exceptions, with a reason and an approver

```toml
[[tool.law.exception]]                         # [[exception]] in law.toml
rule = "lexis.no-elif"
path = "src/shop/stores.py"
reach = "pragma"                               # licenses `# law: ignore[lexis.no-elif]` there
reason = "two stores differ: a table would hide it"
approved = "Damien, 2026-12-01"
expires = "2026-12-31"                         # optional: past it, the exception is a finding
```

`reach = "file"` silences the rule's findings in the path; `reach = "pragma"` only licenses the pragmas written there.
An exception nothing uses is reported (`law.exception-unused`), and one past its day too (`law.exception-expired`).

## Pragmas

```python
elif kind is Kind.STORE:  # law: ignore[lexis.no-elif]
```

A pragma silences one line, and only when an exception licenses it; otherwise it is itself a finding (`law.pragma`).
ruff's `# noqa: <code>` is read as the catalog rule that carries that code.

```bash
law exceptions init       # one exception per unlicensed pragma, its reason from the `###` line above, for the owner to sign
```
