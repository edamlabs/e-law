# Catalogs

A catalog is a directory of deterministic rules and profiles. e-law ships none: each project keeps its catalogs
git-tracked in its own repository, the way it keeps its `ruff.toml`. A catalog's edit is a commit of the project that
holds it, never a release of e-law.

## Use one

```toml
# pyproject.toml
[tool.law]
catalog = ["eager", "rust/eager", "findr", "./vendor/mine"]
```

A source is read in one of two forms:

| Form | Reads as | Directory |
|---|---|---|
| a name: one lowercase word (`findr`), or a language and a word (`rust/eager`) | a catalog the project tracks | `<project root>/.law/catalog/<name>/` |
| anything else: `./vendor/mine`, `mine/`, `vendor/rules`, `/opt/rules` | a path, from the project root or absolute | the directory itself |

The test is the text, never the disk: a name has no dot, no trailing slash and at most the one language segment. A
directory whose path would read as a name takes a `./` or a trailing `/` (`rust/eager` is a name; `./rust/eager` and
`rust/eager/` are paths).

A name whose directory is missing is a load fault naming where the project must track it:

```text
pyproject.toml: no catalog `findr`: the project must track it at .law/catalog/findr/ (`taxis law sync` lands it)
```

```sh
law catalog list          # the catalogs below .law/catalog/: name, version, path
law catalog show findr    # one catalog: rules by set, profiles, prose
law catalog verify        # the configuration's catalogs, loaded, each with its sha256
```

## Ship one

A catalog is a directory; its owner publishes it however it likes, and each project that uses it tracks a copy at
`.law/catalog/<name>/` (`taxis law sync` lands it). A later catalog extends the earlier: a rule id declared twice is a
load fault.

```
.law/catalog/findr/
  catalog.toml          # name, version, description, sets
  rules/*.yml
  profiles/*.yml
```

The base catalogs, `eager` (`catalog/python/eager/`) and `rust/eager` (`catalog/rust/eager/`), live in this repository
as directories: the bases other projects copy, and the ones e-law's own tests and its own check read, by path.

## Proving a catalog

```bash
law test --catalog eager          # every rule against its cases (the project tracks it)
law test --catalog ./vendor/mine  # or any directory
law coverage --catalog eager --by set
```

A catalog with `require-cases = true` refuses to load a rule without a passing and a breaking case. → [A rule, whole](../authoring/rules.md)
