# Catalogs

A catalog is a directory of deterministic rules and profiles. e-law carries one built in, `eager`; any other one
ships as a Python distribution and is installed by uv, which pins it, hashes it and reproduces it in CI.

## Use one

```toml
# pyproject.toml
[tool.law]
catalog = ["eager", "findr", "mine/"]   # built-in, installed, a directory of the project
```

Install the catalog where `law` runs:

```sh
uv tool install 'e-law[python]' --with findr-lib   # the global tool, with the catalog beside it
uv add --dev 'e-law[python]' findr-lib             # or pinned in the project: uv.lock holds both, `uv sync` in CI
```

`law` resolves a name in this order: the built-in catalogs, then the catalogs installed in the project's `.venv`, then
those installed in its own environment. A name two sources declare is a load fault naming both: nothing is chosen
silently.

```sh
law catalog list          # every catalog it can load: name, version, origin, path
law catalog show findr    # one catalog: rules by set, profiles, prose
law catalog verify        # the configuration's catalogs, loaded, each with its sha256
```

## Ship one

A catalog lives inside a package and is declared by an entry point in the `e_law.catalog` group; the value is the
dotted path of its directory.

```
findr-lib/
  pyproject.toml
  src/findrlib/catalog/python/findr/
    catalog.toml          # name, version, description, sets
    rules/*.yml
    profiles/*.yml
```

```toml
# findr-lib/pyproject.toml
[project.entry-points."e_law.catalog"]
findr = "findrlib.catalog.python.findr"
```

The first level under `catalog/` is the language the catalog judges; `eager` is `catalog/python/eager/` in this
repository.

## Set the strictness

```toml
[tool.law.rules]              # as ty's [tool.ty.rules]
"ALL" = "warn"                # adopt gently: every finding a warning
"natures.*" = "error"         # the most specific selector wins
"lexis.no-loop" = "ignore"    # not run
```

```sh
law check --warn 'natures.*' --error ost.no-init     # over the configuration
law check --exit-zero                                # report, never fail (an advisory hook)
law check --error-on-warning                         # fail on any finding
```

A dated adoption (`adopt = { until = "2026-12-31" }`) softens `law.pragma` and the rules it names until its day.

## Silence a rule file by file

As ruff's `per-file-ignores`, a glob from the project root and the rules none of whose findings there is reported — a
library's root `__init__.py`, which its public surface needs:

```toml
[tool.law.per-file-ignores]          # law.toml: [per-file-ignores]
"src/findrlib/__init__.py" = ["ost.no-init"]
"src/*/generated/**" = ["lexis.*", "ost.*"]
```

## Declare an exception

Exceptions live in the configuration itself — no file of their own — with one syntax in both homes:

```toml
# pyproject.toml                         # law.toml: the same table, as [[exception]]
[[tool.law.exception]]
rule = "lexis.no-elif"                   # a selector: an id, a glob, a tag
path = "src/pkg/stores.py"
reach = "pragma"                         # licenses `# law: ignore[...]` there; "file" silences the rule there
reason = "two stores differ: a table would hide it"
approved = "Damien, 2026-12-01"
expires = "2026-12-31"                   # optional: past it, the exception is a finding
```

`law exceptions init` prints one per unlicensed pragma, in the configuration's own form, its reason read from the
`###` line above the pragma, `approved` left empty for the owner to sign. A separate exceptions file
(`exceptions = "…"`) is the former form: still read, and `law exceptions init` prints its entries in the new form to
move them.
