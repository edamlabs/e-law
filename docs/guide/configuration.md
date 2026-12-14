# Configuration

`[tool.law]` in `pyproject.toml`, or `law.toml` — the same keys, never both in one directory. `law` looks for it from
the working directory up.

```toml
[tool.law]
category = "library"                   # application (the default) or library: a rule may judge only one of them
roots = ["src", "tests"]               # what is walked
catalog = ["eager", "findr", "mine/"]  # built-in, installed, or a directory; a later one extends the earlier
select = ["ALL"]                       # the rules run: ALL, an id, a glob (lexis.*), a tag (law=5)
ignore = ["kairos.*"]                  # never run; ignoring wins

[tool.law.rules]                       # each rule's level, as ty does it
"natures.*" = "warn"

[tool.law.per-file-ignores]            # as ruff spells it
"src/shop/__init__.py" = ["ost.no-init"]

[[tool.law.exception]]                 # a place a rule may break, with its reason and its approver
rule = "lexis.no-elif"
path = "src/shop/stores.py"
reach = "pragma"
reason = "two stores differ: a table would hide it"
approved = "Damien, 2026-12-01"

[tool.law.seal]                        # the exceptions signed by their owner: see "Sealing the exceptions"
signers = ".law/allowed_signers"
signature = ".law/exceptions.sig"

[tool.law.profiles.driver]             # a kind's profile, tuned: what the project adds to the catalog's
categories = ["insurer"]
line = ["shop.ports.providers.base.ProviderPort"]

[tool.law.profiles.logic]              # the closed list of companions of a folder of entities, extended
companions = ["rules"]

[tool.law.profiles.test]               # test files owed no module of the mirrored folder, one by one
exempt = ["test_form_*.py"]

[tool.law.genos.drivers]               # the same, seen as a tree cut by categories
cap = 20

[tool.law.katoptron.lifespan]          # a tree cut by the entity it serves
extra = ["base", "root"]
```

A kind the house does not know is not declared here: `profiles` only tunes a known one. It is catalog data, in a catalog
directory of the project's own (`catalog = ["eager", ".law/catalog"]`); see "Profiles and sets" for `base` and `shared`.

In `law.toml` the same tables drop the `tool.law.` prefix: `[rules]`, `[per-file-ignores]`, `[[exception]]`,
`[profiles.driver]`, `[seal]`.

## A library or an application

`category` says which part of the law binds the project. Most rules bind both. A few judge an application only —
`natures.dead-error` (a library's errors are its consumers' to catch) and `natures.door-tree` (a library's door is a
class its host mounts). `law rule` lists what the declared category runs; `law test` proves every rule whatever it
declares.

## What a project sees

```bash
law rule                     # every selected rule, one line each
law profile driver           # a kind's effective profile: the catalog's defaults, then the project's own
law catalog list             # every catalog it can load, and where it comes from
```

## The command line wins

`--select`, `--ignore`, `--error`, `--warn` and `--catalog` replace or override the configuration for one run.
