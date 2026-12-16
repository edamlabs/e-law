<p align="center">
  <a href="https://github.com/edamlabs/e-law/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/edamlabs/e-law/ci.yml?label=test" alt="CI"></a>
  <a href="https://pypi.org/project/e-law/"><img src="https://img.shields.io/pypi/v/e-law?color=166b7e" alt="PyPI"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-%3E%3D1.94-orange?logo=rust&logoColor=white" alt="Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/edamlabs/e-law?color=166b7e" alt="License"></a>
</p>

<p align="center">
  <img src="assets/logo.svg" alt="e-law" height="110" />
</p>

**The law of a codebase, as deterministic rules.** e-law checks a project against a catalog of rules — where each
thing lives, what it is called, what it may import, how a class is laid out — and fixes what it can. It is the check a
coding agent runs on what it just wrote: after every edit the fast check of that file, at the end of every turn the
whole project, so the agent fixes the code before it moves on.

- **One binary, in Rust.** Its own engines read the tree, the code's shape and the import graph, in milliseconds a
  file; ruff, ty and tach run behind it where a rule asks them.
- **Rules are data.** A catalog is YAML: each rule with its message, its scope, its severity, its fix and the cases that
  prove it — `law test` runs them. e-law ships none: the project tracks its own, in `.law/catalog/`.
- **Agnostic and open.** Any capability serves deterministic rules for any code; `eager` is one catalog among those a
  project tracks.

## Install

```bash
uv tool install 'e-law[python]'       # the tool, with the engines Python catalogs call
uv add --dev 'e-law[python]'          # or pinned in a project: uv.lock holds it, `uv sync` in CI
```

| Extra | For |
|---|---|
| `python` | ruff, ty and tach, which Python catalogs call |
| `git` | prek, the git hook runner |

## Usage

```toml
# pyproject.toml (or law.toml)
[tool.law]
roots = ["src", "tests"]
catalog = ["eager"]                    # .law/catalog/eager/ in the project, or a directory path
```

```bash
law check                              # report; exit 1 on an error
law check --fix                        # apply the safe fixes; --unsafe-fixes for the rest
law check --fix-into                   # fix a copy beside the project and check it again
law rule ost.no-init                   # one rule: message, scope, fix, cases
law profile driver                     # the effective profiles: the catalog's defaults and the project's own
law test --catalog eager               # prove every rule against its cases
```

### In a coding agent

```bash
law hooks install                      # Claude Code and OpenCode, this project
law hooks install --scope user         # every project of this user
```

After an edit, `law check --fast` on the file; at the end of a turn, the whole check. An error goes back to the model;
a warning never blocks. → [docs/guide/agents.md](docs/guide/agents.md)

### Strictness, as ty does it

```toml
[tool.law.rules]
"ALL" = "warn"                         # adopt gently
"natures.*" = "error"                  # the most specific selector wins
"lexis.no-loop" = "ignore"

[tool.law]
adopt = { until = "2026-12-31" }       # until then, unlicensed pragmas warn and silence their line
```

```bash
law check --warn 'natures.*' --error ost.no-init --exit-zero
law exceptions init                    # one exception per unlicensed pragma, for the owner to sign
law entities init                      # the registry of the entities the project holds, for the owner to sign
```

### Catalogs

e-law ships no catalog. A project keeps its own, tracked in git beside its `ruff.toml`, at `.law/catalog/<name>/`: a name
in `catalog` is that directory. A path (`./vendor/rules`, `rules/`, an absolute one) is read as it stands.

```bash
law catalog list | show <name> | verify
```

`taxis law sync` lands a project's catalogs where they are read. A catalog's edit is a commit of the project that holds
it, never a release of e-law. → [docs/guide/catalogs.md](docs/guide/catalogs.md)

## Engines

| Engine | Judges |
|---|---|
| `tree` | what a directory holds: names, categories, mirrors, companions, one unit a file |
| `pattern` | a shape in the code (ast-grep), with a fix |
| `shape` | what a module and a class body hold, and in what order |
| `members` | what a class inherits and the order of its methods |
| `profile` | an entity kind's line, bases, methods |
| `metric` | a module's size against its kind's threshold |
| `graph` | the import graph: cycles, orphans, who reads what |
| `parity` | the names a class declares against the modules beside it |
| `dotenv` | the keys of the project's dotenv files against the settings its classes declare, each under a section |
| `entity` | the classes that bear a nature's surname and the folders of a layer against the registry the configuration holds and the seal signs |
| `ruff`, `ty`, `tach` | their own rules, behind e-law's ids, severities and exceptions |

## Development

```bash
make install     # toolchain, cargo-deny, git hooks
make check       # fmt, clippy, tests, cargo-deny — what CI runs
make wheel       # the wheel, the binary inside, into dist/
```
