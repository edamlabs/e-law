# What it is

A codebase has a law: where an entity lives, what a module may import, how a name is spelled, how a class lays out its
methods. Most of it is written in prose — a style guide, a review checklist, the memory of whoever wrote it first — and
prose drifts. e-law turns that law into **deterministic rules** a machine checks on every change.

## What it checks

| Kind of law | Example | Engine |
|---|---|---|
| Where things live | an entity in `providers/drivers/<category>/<capability>/` | `tree` |
| What things are called | a class carries its kind as surname: `PostgresDriver` | `tree`, `shape` |
| What a module may import | ports and providers never import engines | `graph` |
| How code is shaped | no `elif` ladder, no `.unwrap()` outside the tests | `pattern` |
| How a module and a class lay out | constants on top, privates then publics | `shape`, `members` |
| What a kind of entity has | every driver opens, closes and answers `health()` | `profile` |
| How big a thing may grow | an entity past 500 lines becomes a package | `metric` |
| What the tools already know | ruff, ty, tach findings under e-law's ids | `ruff`, `ty`, `tach` |

## How it is built

- **A catalog** holds the rules: YAML, one rule a block, each with its cases. `law test` proves every rule against
  them; a catalog that requires its proof refuses to load without them.
- **A project** chooses its catalogs and tunes them in `pyproject.toml` (`[tool.law]`) or `law.toml`: which rules run,
  at which level, where they do not apply.
- **A run** walks the roots, parses each file once, runs every engine, and reports — text, JSON, SARIF or Markdown —
  with the fixes it can apply.

## Not a linter's replacement

ruff, ty and tach stay: e-law runs them where a rule asks, and adds what none of them sees — the tree, the layering,
the house's names and the shapes a project chooses. It is agnostic: any catalog, for any code its engines read.
