# The engines

Each rule names one engine in `check.engine`; the rest of `check` is that engine's spec. Below, each engine with a
rule of `eager` that uses it.

## `tree` — what a directory holds

Names, allowed and banned entries, required ones, categories, mirrors, companions, one unit a file. Language-free.

```yaml
check:
  engine: tree
  dirs: ["src/*/providers/drivers", "src/*/providers/adapters"]   # the directories judged
  allow: ["*/"]                       # entries allowed; deny, require, name, holding, categories, twins, units…
```

`stray: true` flags a directory that holds nothing but a `__pycache__`. `companions: {kind, judge: {family: {allowed}}}`
judges a folder of several entities — modules or folders holding a class that bears the surname of a folder above
(`agents/` → `Agent`) — by who reads each declared companion: none, nobody's; one, that entity's, which becomes its
package; several, the family's, which is `base.py` or a stem of `allowed`. `ported: {bare, shape}` extends an entity-port
check to a class with no method once a sibling descends from a contract, and to a class that has every member of the
Protocol named for it without subclassing it. `mirror: {exact, by}` asks the stem of a test to equal a module, the files
a project exempts under `[tool.law.profiles.<by>] exempt`.

## `pattern` — a shape in the code

An [ast-grep](https://ast-grep.github.io/) rule, carried verbatim, in the catalog's language; it may carry a fix.

```yaml
check:
  engine: pattern
  rule:
    kind: assignment
    inside: {kind: expression_statement, inside: {kind: module}}
  fix: '$NAME: Final$ARG = $VALUE'    # optional, with `imports` the fix needs
```

## `shape` — what a module and a class body hold, and in what order

```yaml
check:
  engine: shape
  constants: {top: true}              # classes {count, name, bases}, functions {max, asynchronous, name}, body {split, alone}
```

## `members` — what a class inherits, the order of its methods

```yaml
check:
  engine: members
  lineage: {common: [common]}         # a private serves a public of its own class or its line
```

## `profile` — what an entity kind has

```yaml
check: {engine: profile, kinds: [port], aspect: never}   # methods, attributes, line, bases, never, coroutines…
```

## `metric` — how big a thing may grow

```yaml
check: {engine: metric, kinds: [driver, adapter, engine, processor], measure: lines, over: lines, relocate: package}
```

The threshold `over` names is the kind's profile's (`thresholds: {lines: 500}`), tuned by a project.

## `layout` — the crates a project shapes

```yaml
check: {engine: layout, aspect: modules}     # imports, required, depends
```

Reads Rust. The crates are the project's, in its configuration (`[layout.<name>]` in `law.toml`, `[tool.law.layout.<name>]`
in `pyproject.toml`); a rule's `cases` carry a `layout` table of the same shape, since a catalog cannot know the names.

```toml
[layout.domains]
crates = "crates/domains/*"                  # a glob of crate directories from the project root
modules = ["lib", "engine", "facts", "adapters", "model", "bank"]
[layout.domains.imports]                     # what each module may read by `use crate::<module>`
facts = []
adapters = ["facts", "bank"]
engine = ["*"]                               # `*`: every module; a module with no row is not judged

[layout.core]                                # a layout may judge a crate's manifest alone: no `modules`
crates = "crates/core"
depends = []                                 # the crates of the project its [dependencies] and [build-dependencies] may name
```

`required` (on a layout with `modules`) lists the modules every crate the glob names must have, `x.rs` or `x/mod.rs`; the
rest of `modules` is optional.

`modules` finds a top-level module of the crate's `src/` (`x.rs`, `x/mod.rs`) the layout does not declare. `imports` finds
a `use crate::<module>` — plain, listed (`crate::{a, b}`), aliased or glob — of a declared module that the importing
module's row lacks; a module always reads itself, a name that is no declared module (an item re-exported at the crate
root) is not judged, and only `use` is read, never an inline path. `required` and `depends` judge the whole project (a run over
named paths skips them): `required` finds a crate lacking a required module; `depends` finds a dependency on another crate
of the project (a package of a `Cargo.toml` under the roots) that its layout's `depends` does not list, a dependency that
is no crate of the project being cargo's and deny's, never judged here.

## `graph` — the import graph

```yaml
check:
  engine: graph
  aspect: cycle                       # orphan, edge, spread, serves, twice
```

`orphan` counts as importers only the modules `importers` names (`src/**`: a module only the tests import is dead);
`twice` flags a top-level class name that two modules of one entity both write.

## `parity` — the names a class declares against the modules beside it

```yaml
check:
  engine: parity
  names: {class: "{Dir}State", of: attributes}
  entries: {beside: true, mirror: true}
  relation: names-in-entries
```

`entries` is one of three: `beside: true` (the modules and packages of the declaring file's directory, `mirror: true` the
directory its `models/` path stands for), `glob: "<pattern>"` (the stems of the files it matches) or `stem: true` (the
modules and packages of `src/<pkg>/<stem>/`, `<pkg>` the declaring file's package and `<stem>` its own stem:
`src/pkg/state/engines.py` is judged against `src/pkg/engines/`; a layer that does not exist has no entries). `exclude`
leaves entry names out of any of them.

## `dotenv` — the dotenv files against the settings

```yaml
scope: {include: ["src/*/infra/config/**/*.py", "src/*/infra/settings.py"]}   # where the settings classes sit
check: {engine: dotenv}
```

The settings are the upper-case annotated attributes of every class with a base named `*Settings*` in the scope's files;
the environment name of one is its string `validation_alias` or `alias` (every string of an `AliasChoices(…)`), else the
attribute under the class's `env_prefix='…'`, compared in upper case. The keys are those of `.env`, `.env.example` and
`.env.*.example` at the project root, `KEY=value` or commented `#KEY=`; `### …` is prose and `##### NAME #####` heads a
section. A finding is a key that names no setting (with the nearest, when one is close), or a key before any section. A
section whose header says `(foreign)` holds the keys something else reads (a script, compose) and spares them the first.
A prefix or an alias written any other way than a string is not read, and a project with no settings class has nothing
to judge. Only a whole run reads the dotenv files, never a run over named paths. It proves by `files` cases.

## `entity` — the entities against the registry

```yaml
scope: {include: ["src/**/*.py"]}
check:
  engine: entity
  surnames: [Engine, Processor, Runner, Driver, Adapter, Port]
  layers: ["src/*/engines", "src/*/processors", "src/*/providers/drivers", "src/*/ports", "src/*/logic"]
```

An entity is a top-level class of a module in the scope whose name ends in one of the `surnames`, or a folder under the
root of a `layers` glob (the root itself is not one) that holds a Python module of the scope. The registry is the
project's, in its configuration, and the seal signs it with the exceptions:

```toml
[entities]                     # [tool.law.entities] in pyproject.toml
classes = ["VaultEngine"]
folders = ["src/pkg/engines/vault"]
```

A finding is an entity the registry does not list (a class at its name, a folder at the folder), and a listed entry that
names no entity (stale, at the configuration file): the registry stays true. An absent registry lists nothing. Each
finding says where the entry goes and, with a `[seal]`, how the owner signs again. The seal's canonical text carries one
sorted line per entry (`entity class="X"`, `entity folder="…"`), none when the registry is empty. `law entities init`
prints the registry as the project stands. Only a whole run judges the registry, never a run over named paths. It proves
by `files` cases, whose `law.toml` is the project's configuration.

## `ruff`, `ty`, `tach` — the tools, behind e-law's ids

```yaml
check: {engine: ruff, code: T201}                          # settings: the ruff configuration the rule needs
check: {engine: ty}
check: {engine: tach, code: UndeclaredDependency}
```

Their findings take the rule's id, severity, levels and exceptions; their engines come with `e-law[python]`.

A ruff rule may spare what ruff cannot: `exempt` is an ast-grep `rule`, and a diagnostic that starts inside a node it
matches is no finding. `ost.method-docstring` spares a `Protocol` method whose body is `...` so:

```yaml
check:
  engine: ruff
  code: D102
  exempt:
    rule:
      kind: function_definition
      inside: {kind: class_definition, has: {field: superclasses, regex: '\bProtocol\b'}, stopBy: end}
      has: {field: body, kind: block, regex: '^\.\.\.$'}
```

## What reads which language

| Engine | Python | Rust |
|---|:---:|:---:|
| `tree`, `pattern` | ✓ | ✓ |
| `metric` (`lines`), `layout` | ✓ (`metric`) | ✓ |
| `shape`, `members`, `profile`, `graph`, `parity`, `dotenv`, `entity` | ✓ | — |
| `ruff`, `ty`, `tach` | ✓ | — |
