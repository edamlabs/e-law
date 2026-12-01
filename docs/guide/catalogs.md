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

## Proving a catalog

```bash
law test --catalog eager          # every rule against its cases
law coverage --catalog eager --by set
```

A catalog with `require-cases = true` refuses to load a rule without a passing and a breaking case. → [A rule, whole](../authoring/rules.md)
