# Changelog

## [Unreleased]

## [0.15.0] - 2026-12-23

The house's provider category `document` becomes `file`: across the house, a `document` is a stored piece of a docstore (document, vector, graph), and what reads files is a `file`. Breaking: the default category list changes.

### Changed

- Catalog `eager`, `profiles/natures.yml`: the default `categories` of the `driver` and `adapter` profiles read `[store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer]`, `document` removed. The messages of `natures.driver-category`, `natures.adapter-category`, `natures.ports-category`, `natures.mirror-drivers` and `natures.mirror-adapters`, their docs and the `category_fixed` expectation state the new list; the rules' own cases use `file`, and an invalid case holds a `providers/{drivers,adapters}/document/` folder (`law test`: 249 rules, 1318 cases; `eager` proof 1320).
- Migration: a project with `providers/(drivers|adapters)/document/` either renames the folder (and `ports/providers/document.py`, `api/lifespan/providers/*/document.py`) to `file`, or keeps the word as its own category: `[tool.law.profiles.driver] categories = ["document"]` (the declared list extends the default).

## [0.14.0] - 2026-12-17

The Rust catalog gains the three rules e-graph had been keeping by hand: a module's size, a bank per entity, and a project's own module taxonomy and import table.

### Added

- `metric` reads Rust: `measure: lines` over a profile's home, a blank line and a plain `//` line silent as a `#` line is in Python (a doc comment, `///` or `//!`, counts); the other measures remain Python's. A rust catalog may now hold `metric` and `layout` rules (`rust/eager` has `profiles/stratify.yml`, kind `crate-module`, `lines: 500`).
- Engine `layout` (Rust) and the project's `[layout.<name>]` table (`crates` glob, `modules`, `imports`; `[tool.law.layout.<name>]` in `pyproject.toml`), with `cases.layout` for a rule's own proof. Aspect `modules` finds a top-level module of a crate's `src/` the layout does not declare; aspect `imports` finds a `use crate::<module>` its importer's row does not allow (`*` lets all). `crates/law-engine/src/layout.rs`.
- Layout keys `required` (modules every crate of a glob must have) and `depends` (the crates of the project its manifest may depend on, `*` for any), judged on the whole project by aspects `required` and `depends`; a layout without `modules` judges manifests alone. Rules `ost.crate-required` and `natures.crate-depends` (15 rules, 85 cases). The e-graph crate table (core → none, engine → core, domains → core and engine, wasm → core, cli → any) is a handful of `[layout.*]` tables.
- Catalog `rust/eager` 0.2.0, 15 rules, 85 cases: `stratify.crate-module-lines` (no module under a crate's `src/` past 500 lines), `stratify.bank-parts` (a `bank.rs` holding several inline `mod` blocks is `bank.rs` beside `bank/<entity>.rs`), `ost.crate-modules` and `natures.crate-imports` (the layout's taxonomy and import table).

## [0.13.1] - 2026-12-16

Two gaps in the state-tree mirror rules, found by aivo-agents.

### Fixed

- `parity`: a mapping's key is an index, never a branch. A subscripted `Mapping`, `MutableMapping`, `dict` or `MappingProxyType` (matched by its last dotted segment) is judged for lent-ness by its value arguments alone, nested mappings recursing and `X | None` around it still working; the container name counts as foreign as before. `viewers: Mapping[Graph, Viewer]` with `Graph` the package's own enum and `Viewer` a dependency's is lent; a mapping whose value is the package's own class is not, and a dependency's key lends nothing (`crates/law-cli/tests/parity_engine.rs`: two tests, five invalid shapes).
- Catalog `eager`, `ost.state-mirrors-process`: `api` is no longer excluded. `state/api.py` holds a real `ApiState` mirroring `api/`, and ProcessState's `api` branch is judged like every layer (a ghost without `state/api.py`); the framework's own state lives in `api/`, never in `state/`. Message and cases updated; `ost.state-mirrors-layer` message and cases state the mapping rule (`eager` proof: 1316 cases, was 1312).

## [0.13.0] - 2026-12-16

e-law carries no catalog. Each project keeps its own, git-tracked in its repository, and a catalog's edit never needs an e-law release. Breaking.

### Changed

- A catalog name in `catalog` (alias `catalogues`) is the directory the project tracks: `findr` reads `<project root>/.law/catalog/findr/`, `rust/eager` reads `.law/catalog/rust/eager/`. A name is one lowercase word or a language and a word; anything else (`./vendor/mine`, `mine/`, `vendor/rules`, an absolute path) is a directory path as before. A directory that would read as a name takes `./` or a trailing `/`. The rule is the text, unchanged from the former built-in-or-path split, so a configuration that named a directory still does.
- A name with no tracked directory is the load fault `UnknownCatalogue`, now saying where the project must track it: `no catalog `findr`: the project must track it at .law/catalog/findr/ (`taxis law sync` lands it)`.
- `law catalog list` lists what the project tracks below `.law/catalog/` (name, version, path; JSON `origin` dropped), not the built-in and installed catalogs.
- `law-config`: `load(&project)` takes no resolver; `Source::Builtin` is `Source::Name`; `Origin`, `Bundle` and `Builtins` are gone. `Fault::UnknownCatalogue` keeps its fields.
- e-law checks itself with the base catalogs by path (`./catalog/python/eager`, `./catalog/rust/eager`); the bases stay in this repository as directories, read as such by the tests (`crates/law-cli/tests/eager.rs`, formerly `builtin.rs`: same counts, 249 rules for `eager`).

### Removed

- The embedded catalogs (`crates/law-cli/src/build.rs`, `builtin.rs`) and the `e_law.catalog` entry-point loader (`installed.rs`): a catalog a Python package declared is no longer found by `law`; the project tracks a copy (`taxis law sync`). The two-sources-declare-one-name fault is gone with them.
- Evidence: `crates/law-cli/tests/catalog.rs` (name, language name, path forms, absolute path, missing directory fault, no built-in resolves, list, show, verify) and `crates/law-config/tests/load.rs`; `law check` on aivo-agents with its `.law/catalog/{eager,findr}` is finding-for-finding identical to 0.12.4 with `eager` built in and `findr` installed.

## [0.12.5] - 2026-12-16

The state tree's mirror rules read sub-branches: a branch may nest, and a category a dependency provides whole owes nothing.

### Added

- `parity` (stem mode): an attribute typed by a class declared in the same file is a sub-branch. The attribute still names an entry of the layer; the
  sub-branch's own attributes are judged against that entry's folder (same exclude, same lent rule, recursively, a class that holds itself ends).
  A sub-branch whose attribute names no entry is one finding, not one per attribute.
- `parity`: lent is transitive. An attribute typed by a non-empty class of the same file whose every attribute is lent is itself lent
  (`ProvidersState.model: ModelState` of `chat`, `decide`, `fallback` imported from a dependency owes no `ports/providers/model.py`); a mixed
  sub-branch, or an empty class, is not lent.

### Changed

- `ost.state-mirrors-layer` no longer excludes `infra`: it is an entry like any other, and its runners are judged as a sub-branch. Messages of it
  and of `ost.state-mirrors-providers` state both clauses.
  Evidence: 10 cases added (7 and 3), 8 Rust tests in `parity_engine.rs`; `law test --catalog eager`: 249 rules, 1312 cases, 0 failed.

## [0.12.4] - 2026-12-16

An entity's contract is not the entity: logic may read an engine's or a provider's `models` and `ports`.

### Fixed

- `natures.logic-ports-only` no longer refuses `from <pkg>.engines.<x>.models|ports import …` (nor the `import` form): an entity's companion
  `models` and `ports` modules are types, not the concretion the rule keeps out of `logic/`. A library that keeps an engine's values and
  needs beside it (as `natures.model-own` asks) no longer forces per-file ignores on every app that reads them (findr-ground: 14).
  Evidence: three valid and two invalid cases added; `law test --catalog eager`: 249 rules, 1302 cases, 0 failed.

## [0.12.3] - 2026-12-16

State branches get their own layer, `state/`, and `models/` becomes the floor, values only.

### Changed

- `state/` layer law (0.12.1): state branches live in `src/<pkg>/state/<layer>.py`, the root in `state/process.py`; `models/` is the floor, values only.
- Engine `parity`: `entries: {stem: true, exclude: [...]}` judges `src/<pkg>/state/<layer>.py` against the twin directory `src/<pkg>/<layer>/` named by the file's stem; exclusive with `beside`/`glob`/`mirror` in serde and in the JSON schema. Evidence: four tests in `crates/law-cli/tests/parity_engine.rs` (valid, ghost, exclude, missing twin) and the serde/schema agreement cases in `crates/law-config/tests/parity.rs`.
- eager catalog added: `natures.models-floor` (graph, edge: `models/` imports nothing of state, engines, processors, providers, ports, logic, systems, doors), `ost.state-mirrors-layer` (stem), `ost.state-mirrors-providers` (glob `src/*/ports/providers/*.py`, lent attributes exempt), `ost.state-mirrors-process` (beside, `api` excluded).
- eager catalog retired: `ost.model-state-mirrors-tree`, `ost.state-mirrors-tree`. Rewritten: `natures.state-pure` (now also denies `models/**/state.py`), messages of `natures.layer-root`, `natures.models-layer`, `natures.src-layer`; layer profile gains the category `state`.
- Evidence: `law test --catalog eager`: 249 rules, 1295 cases, 0 failed; `law check` on itself passes; `cases` goldens re-blessed only for the three reworded messages.
- `natures.state-pure` no longer scans `infra/`: `infra/state.py` is the node `State` and stays allowed (its dirs are the named layers plus `models`); valid case added.

## [0.12.0] - 2026-12-15

Every entity a project holds is declared, and the declaration is signed.

### Added

- **`natures.entity-declared`** (error; new engine `entity`): a class that bears a nature's surname — `Engine`,
  `Processor`, `Runner`, `Driver`, `Adapter`, `Port` — and a folder holding a Python module under a layer's root
  (`engines`, `processors`, `providers/drivers`, `providers/adapters`, `ports`, `logic`, `api`, `mcp`, at any depth) must
  be listed in the project's registry; an entry that names no entity is a finding too, so the registry stays true.
  `src/` only. Damien's rule, 15/12: a new engine, runner, driver or layer folder landed with every gate green and nobody
  had approved it. The surnames and layers are the rule's spec: the profiles carry no `Runner`, and their homes would
  hide a class written outside its home.
- **`[entities]`** (`[tool.law.entities]` in `pyproject.toml`): `classes` and `folders`, typed, unknown keys refused; an
  absent registry lists nothing, so every entity is a finding. Each finding says where the entry goes and, with a
  `[seal]`, how the owner signs again.
- **The seal signs the registry.** `law seal canonical` adds one line per entry, sorted — `entity class="X"`,
  `entity folder="…"` — between the exceptions and the pragma counts; a project with no registry yields the same bytes as
  before, so its signature keeps verifying.
- **`law entities init`** prints the registry as the project stands, for the owner to review and sign, as
  `law exceptions init` scaffolds the exceptions.
- Proven by eleven cases (five `valid`, six `invalid`: an unlisted `*Engine`, an unlisted folder under `engines/`, a
  stale class, a stale folder, a nested folder, a driver) and `crates/law-cli/tests/registry.rs` (`law test`: 247 rules,
  1289 cases). On copies of today's `src/`: findr-ground needs 136 classes and 89 folders registered, aivo-agents 107
  classes and 88 folders — each repo adopts it with its bump.

## [0.11.0] - 2026-12-15

A dotenv file read as the settings tree: its sections are the settings' clusters.

### Added

- **`banks.env-clustered`** (error; engine `dotenv` with `clusters: true`): each section of `.env`, `.env.example` and
  `.env.*.example` is `##### CLUSTER #####` — the settings cluster that declares its keys, the file's stem under
  `config/` in capitals (`infra/config/infra.py` is `INFRA`, `infra/config/logic/memory.py` `LOGIC`, `infra/settings.py`
  `SETTINGS`) — or `##### NAME (foreign) #####`; a key sits under the cluster that declares it; no line is anything but
  the file's first comment, a section, a key (commented, `#KEY=` or `# KEY=`) or blank: a key's documentation is its
  setting's description. A key no setting declares, or under no section, stays `banks.env-declared`'s. Damien's rule,
  15/12, from aivo-agents (HOLMES).
- Proven by six cases (two `valid`: clusters with a foreign section and a commented key, a nested config folder; four
  `invalid`: a key under another cluster, a `###` line, a free-text header, a second comment). On copies of today's
  `.env.example`: findr-ground 65 findings, aivo-agents 227 — each repo adopts it with its bump.

## [0.10.3] - 2026-12-14

Two rules that refused sound code: a contract folded beside a use-case package, and the implementation under
`@overload` signatures.

### Changed

- **`stratify.contract-unit`.** A parity fold's twin may be the use case's package, `logic/<path>/<stem>/`, as well as
  its module, `logic/<path>/<stem>.py`; and the fold no longer asks that the folder, one unit a file, pass `part` files
  — a small, cohesive contract had to explode into one file a class (findr-ground's archive: 21 files). The caps per
  file stay: `part` units, `lines` code lines, one `##### <UNIT> #####` header a class, no function beside them.
- **`symbolon.no-object`.** The implementation right after `@overload` signatures (`overload` or `typing.overload`,
  a method too) is let through: its signature is erased by design and the overloads are its contract; a function
  that merely follows it is still judged.
- Proven by the rules' cases: a fold beside a package and a two-unit fold beside its module turn `valid`, a fold whose
  stem has neither stays `invalid`; two overload implementations `valid`, the function after one `invalid`. On
  findr-ground, `models/logic/memory/archive/{find,ingest,items}.py` renamed after their use cases (`retriever/`,
  `ingestor/`, `collection/`) and `engines/graph/handle.py`'s `walk`: 5 warnings become 0.

## [0.10.2] - 2026-12-14

The first published release of 0.10.1's fix: v0.10.1 was tagged but never published (its macOS wheels never found a
runner).

### Changed

- **Release.** No macOS wheels (GitHub's macOS runners were never acquired, three attempts): Linux x86_64 and
  aarch64, Windows x86_64 and the source distribution.

## [0.10.1] - 2026-12-14 [YANKED: never published]

`natures.model-own` reads a contained model through its container, so splitting the contract one class a file, as
`stratify.contract-unit` asks, no longer turns into false errors.

### Fixed

- **Graph.** Spec key `contained` (on `natures.model-own`): a target's readers include those of every target that
  contains it — names it as a class's base (a reader of `AivoIngest` uses `IngestBase`'s fields), in its field
  annotation (quoted too) or generic argument (`RootModel[list[Hit]]`), or in a type alias's union member or generic
  argument (`Result = Hit | Miss`, `type X = …`, `X: TypeAlias = …`) —, through any chain of containers, by a
  breadth-first walk that visits each module once, so a cycle ends. A unit only used in a method stays an orphan.
- Proven by four new `valid` cases, each red before the fix (a field chain `Rank` → `Hit` → `Found` read by `api`; a
  generic base over a union alias; a cycle through `import … as` and `type`; a base read only through its subclass),
  and an `invalid` one (a unit used only in a method) still flagged; on a copy of findr-ground with
  `models/logic/memory/archive` split one class a file, 14 `model-own` errors become 1, `refused.py`, which only
  `logic` and a method body of `IngestBase` read: a true finding.

## [0.10.0] - 2026-12-14

A project declares its own kinds, and the house's companions rules honour them.

### Added

- Profile key `base`: a kind names its entities by a class they write among their own direct bases (bare or dotted),
  alone or beside `suffix`. The profile engine honours it, and so does every companions judge: a kind that names its
  entities (a `suffix` or a `base`) names them in its home whatever kind the rule judges by, so
  `natures.entity-companion` (kind `logic`) sees `class Choice(Piece)` under a `base: Piece` kind's home as an entity.
- Profile key `shared`: the companions a family of the kind shares in a folder its home reaches;
  `natures.entity-sibling` lets them stand beside `base` and `ports`. Empty by default: strict as before.
- `[tool.law.profiles.<kind>]` declares a kind no catalog does: `home` and a `suffix` or a `base` make it, and the keys
  a known kind takes (`companions`, `categories`, `line`, `thresholds`, `exempt`, `shared`) tune it. A new kind without
  `home`, or without `suffix` and `base`, and a known kind given `home`, `suffix` or `base`, fail the load
  (`MisdeclaredKind`); a known kind may extend its `shared`. `law profile` shows `base` and `shared`, and the
  project's kinds.
- Proven by `crates/law-cli/tests/kinds.rs` (red without each key, green with it; the four misdeclarations) and on a
  copy of aivo-agents on `eager` alone: `[tool.law.profiles.predictor]` (`shared = ["models", "bank"]`) and
  `[tool.law.profiles.piece]` (`base = "Piece"`) clear the two `natures.entity-sibling` findings of
  `logic/predictors/` and the `natures.entity-companion` one of `logic/state/channels`, and nothing else moves.

## [0.9.0] - 2026-12-14

Exceptions are written by their owner alone, and sealed. (0.8.0 was never tagged: this tag carries both.)

### Added

- `[tool.law.seal]` (`signers`, `signature`, `namespace`, default `law-exceptions`): the exceptions and the pragma counts
  of the tree are signed with an SSH key, an `allowed_signers` file naming who may.
- `law seal canonical` prints the signed text: every `[[exception]]` (all fields, sorted) then the pragma count per file
  and rule, stable when lines move; `law seal verify` checks the signature. The owner signs with
  `law seal canonical | ssh-keygen -Y sign -f ~/.ssh/id_damien -n law-exceptions > .law/exceptions.sig`.
- `law.exception-sealed` (reserved, `error`): with a seal configured, a missing, malformed, foreign-namespace,
  unknown-signer or drifted signature fails `law check` (whole runs), and says only the owner re-signs. No level,
  adoption or `per-file-ignores` softens it. Verification is in Rust (`ssh-key`, ed25519), no `ssh-keygen` at check time.
- Proven by `crates/law-cli/tests/seal.rs` (a throwaway ed25519 key, every failure mode, and a signature written by
  `ssh-keygen -Y sign` itself), `make check` and an end-to-end run on aivo-agents' exceptions.

## [0.8.0] - 2026-12-14

What passed `law check` in aivo-agents while carrying ~75 violations of the house law, now refused.

### Added

- `law.exception-invalid`, `law.pragma-dead` (reserved rules) and a scope check on `law.exception-unused`: an exception
  whose reason is a placeholder (`TODO`, `TBD`, `FIXME`, empty, a `## ...` header) or that repeats an earlier entry
  fails; one whose rule's scope excludes its path is stale; a `law: ignore` on a line its rule would not flag is dead.
- `natures.entity-sibling` and `natures.entity-companion` (`tree`, `companions` judge `family`): in a folder of entities
  (`logic/`, `api/`, `cli/`, `systems/`; an entity bears the surname of a folder above it) a companion read by no
  sibling is nobody's, by one is that entity's (its package), by several is the family's `base.py` (or `ports.py`); a
  category folder holds its entities and the closed list of `[profiles.logic] companions` only.
- `natures.entity-port` judges a class with no method once a sibling descends from a contract (`ported.bare`), and flags
  a class that has every member of the Protocol named for it without subclassing it (`ported.shape`).
- `ost.no-stray-dir` (`tree` `stray`): a folder holding nothing but a `__pycache__`.
- `ost.no-twin-class` (`graph` aspect `twice`): a top-level class name written by two modules of one layer.
- `stratify.crate-module-lines`: no module of any layer past 500 lines (the measure only covered drivers, adapters, engines and
  processors; `layer` carries `thresholds: {lines: 500}`).
- `symbolon.no-any-return`: `-> Any` is a finding of this catalogue, no longer silenced by ruff's `per-file-ignores`.
- `elenchos.test-module-only`: a `tests/unit|integration` `test_*.py` holds tests: no class, no function that is no test.
- `[tool.law.profiles.test] exempt = [...]`: the test files a project allows that mirror no module; the `test` kind and
  the `logic` kind's `companions` are new profiles.

### Changed

- `natures.state-pure` bans `<layer>/state.py` outright (the state branch is `models/<layer>.py`); `providers/` no
  longer admits `state.py`.
- `symbolon.port-suffix` judges every Protocol of `src/`, `infra/` and `ops/` included; `symbolon.protocol-home` no
  longer spares them: a shape is a port, named `...Port`, in a ports module.
- `phronesis.no-orphan-module` is an `error` and counts only importers under `src/` (`importers`): a module only the
  tests import is dead.
- `natures.shared-serves` and `natures.shared-spread` count each module of `models/shared/` by its own importers: a
  package of it is no unit.
- `ost.tests-mirror-src` is `exact`: `test_<module>.py`, no `test_<module>_<aspect>.py`.

Proven by `law test` (245 rules, 1263 cases), `make check` and `crates/law-cli/tests/purge.rs`.

## [0.7.0] - 2026-12-10

A dotenv key names a setting.

### Added

- `dotenv` engine and `banks.env-declared` (law 16, BANKS, `error`): a key of `.env`, `.env.example` or `.env.*.example`
  that names no setting is a finding at its line, with the nearest setting when one is close; so is a key before any
  `##### NAME #####` section. A section whose header says `(foreign)` holds the keys a script or compose reads and spares
  them the first. A setting is an upper-case annotated attribute of a `*Settings*` class under `src/*/infra/config/` or
  `src/*/infra/settings.py`; its name is its string alias, else the attribute under the class's string `env_prefix`.
  Proven by `law test` (238 rules, 1213 cases) and `crates/law-cli/tests/dotenv_engine.rs`.

### Security

- serde_json 1.0.157 and serde 1.0.230: RUSTSEC-2026-0649 and RUSTSEC-2026-0650 out of the lock (`cargo deny check` clean).

## [0.6.0] - 2026-12-02

A library is a category e-law knows.

### Added

- `[tool.law] category = "library" | "application"` (default `application`). A rule may name the categories it judges
  (`category: [...]`); `natures.dead-error` and `natures.door-tree` judge an application only. `law test` proves every
  rule whatever the project declares.
- The profile spec's `stateless: [kinds]`: a stateless class of those kinds owes the aspect nothing.

### Changed

- A GENOS cap counts only the categories of the kinds that carry it: `natures.ports-category` no longer counts the
  tree's own `base`, `state` and `ports` against the drivers' and adapters' cap.
- `symbolon.provider-lifecycle` and `natures.provider-spec` leave a stateless in-process adapter alone (no `__init__`,
  `__post_init__`, `__enter__`, `__aenter__`, no field but `ClassVar`s). A driver always owes them.

## [0.5.9] - 2026-12-02

What bringing the organisation's repositories clean under e-law showed it reading wrong.

### Fixed

- **Rust.** `symbolon.no-unwrap` and `ost.no-super-path` see a `#[cfg(test)]` module through the attributes after it
  (`#[cfg(test)]` then `#[allow(…)]` then `mod tests`). A build script a manifest names (`build = "…"` in
  `Cargo.toml`) is a build script, as `build.rs` is: every rule that leaves `build.rs` alone leaves it alone.
- **Exceptions.** `symbol` covers every definition of an `@overload` family, a module-level assignment (`X = …`,
  `X: T = …`), a `type X = …` alias, and a class attribute (`Class.NAME`).
- **Tests.** `ost.tests-mirror-src` exempts `test_imports*.py`, a gate over every module's imports.

## [0.5.8] - 2026-12-02

### Fixed

- e-law builds on Windows: the mirror's link is a symlink chosen by platform. Wheels ship for macOS (arm64, x86_64)
  and Windows (x86_64) besides Linux, so a project testing on Windows no longer builds e-law from its sdist and fails
  on `std::os::unix`. CI holds a Windows build.
- e-law runs under its own law: `make law` (eager and rust/eager) is in the gate and in prek.

## [0.5.7] - 2026-12-02

What an audit of nine repositories of the organisation showed e-law reading wrong.

### Fixed

- **Projects.** A directory with its own `pyproject.toml` or `law.toml` is a project of its own, out of the parent's run
  (`law check -v` names it). `law check .` at the project root keeps the configured `roots`.
- **Graph.** A module with a `__main__` guard or a PEP 723 block is an entry, never an orphan. `from pkg import
  _native` (a compiled submodule or a stub) is no cycle through the package. A test mirrors a `.pyi` stub, and
  `test_init.py` mirrors `__init__.py`.
- **ty without an environment.** With no `.venv`, unresolved imports are left out and one fault says ty ran without
  one.
- **Rust.** `ost.doc-comment-only` admits the house's forms (`// ##### X #####`, a full-width `// ####…`, `// ###
  reason`). `symbolon.no-unwrap` and `ost.no-super-path` skip `#[cfg(test)]` modules. Printing is allowed in
  `src/main.rs`, `src/bin/**` and `build.rs`. `ost.folder-vocabulary` judges only folders holding Python.
- **Python rules.**
  - PEP 723 blocks are no comments (`ost.comment-form`).
  - A Protocol's `...` stub needs no docstring (`ost.method-docstring`).
  - SPARQL is a statement, not prose (`banks.no-prose-*`), and `banks.no-inline-sql` now bans inline SPARQL as it
    does SQL.
  - Flat `models/<x>.py` is `natures.models-layer`'s, not `stratify.one-unit`'s.
  - `os.environ | {...}` handed to a child process is allowed.
  - Dispatch handlers in a `Final` table and singledispatch registrations are allowed.
  - A loop that only spawns into a task group is allowed.
- **Fixer.**
  - The relative-import fix writes only valid absolute names, against the nearest source root, and otherwise offers
    no fix.
  - `[[tool.law.exception]] symbol = "Class.method"` is implemented.
  - A module move takes its mirrored tests and its `tach.toml` paths with it.

## [0.5.6] - 2026-12-02

(0.5.5 was tagged on the wrong commit and never published.)

### Fixed

- A project that declares no tach modules (no `tach.toml`, no `[tool.tach]`) no longer faults the tach rules: they
  have no boundaries to judge there, and tach is not run.
- `ost.state-mirrors-tree` leaves a promoted `logic/ports/state.py` (or `api/ports/state.py`) alone: it is the port of
  the `state` category, not a layer's state branch.
- `ost.tests-mirror-src` exempts `test_contract*.py`: a port's contract test runs every brand through one port and
  mirrors no single module, as a parity test does not.

## [0.5.4] - 2026-12-02

### Changed

- `symbolon.protocol-home` lets `ops/` keep a Protocol beside its only reader, as `infra/` does: an op is an ephemeral,
  agnostic tool, and its Protocol is the shape of what it takes, not a port of the app.

## [0.5.3] - 2026-12-02

The eager catalog covers every structure gate a consumer retired for e-law: 237 rules, 1175 cases.

### Added

- `natures.door-root`: `api/` is a closed set (app, deps, state, models, ports, lifespan, middlewares, router, docs,
  security), a project adds in `[tool.law.profiles.api] categories`.
- `ost.ops-depth`: a stratified ops category holds modules, no folder.
- `natures.providers-root`: `providers/` holds `drivers/`, `adapters/` and a pure `state.py`.
- `natures.{driver,adapter,engine,processor}-flat`: a companion folder of an entity package holds modules only.
- `natures.processor-single`, `natures.engine-single`: a module holding the entity holds that one class.
- `natures.middleware-alone`: a middleware package nests no other middleware.
- `ost.private-class-docstring` (warning).
- `law exceptions init` folds the pragmas of one file, rule and reason into one exception, their lines listed above it.
- A middleware's `HOOK` may be a member of a `StrEnum` of hooks (`Hook.AFTER_MODEL`).

### Changed

- `natures.entity-stem` judges `processor.py` and `engine.py` against their folder (`ocr/engine.py` holds
  `OCREngine`).
- The driver and adapter profiles reach a brand module one level deeper (`providers/<nature>/<category>/<brand>/*.py`).
- `symbolon.ports-only-protocols` reads every module under `ports/`.

## [0.5.2] - 2026-12-02

### Fixed

- The `python` extra asks for `ty>=0.0.110`, no longer `>=0.0.112`: the SARIF output e-law reads exists in ty since
  0.0.92, and the whole suite passes on 0.0.110. A project whose dependency cooldown holds ty back can now install
  `e-law[python]`.

## [0.5.1] - 2026-12-02

### Fixed

- `stratify.logic-companions` no longer reads a promoted ports module (`logic/ports/<cat>.py`, `api/ports/<cat>.py`) as
  an entity with companions: it holds a category's Protocols and no entity.
- The `eager` catalog states its own version, 0.4.0 (it still said 0.3.0).

## [0.5.0] - 2026-12-02

The first release meant to be installed and kept: `uv tool install 'e-law[python]'`.

### Added

- **The `eager` catalog, 226 rules** over the EAGER law (OST, NATURES, LEXIS, BANKS, SYMBOLON, KAIROS, METRON,
  ELENCHOS, PHRONESIS, stratification), each proven by its own cases (`law test`: 226 rules, 1120 cases).
- **`rust/eager`**, built in: e-law reads Rust beside Python, each file in its own grammar.
- **Hooks for agent harnesses**: `law hooks install` writes the hooks of Claude Code (settings) or OpenCode (plugin),
  for the user or the project; `law hook edit` runs after a tool touches a file and hands the findings back to the model.
- **Catalogs as packages**: `law catalog list | show | verify`; a catalog is installed with uv beside the tool or in the
  project's venv and declared in `[tool.law] catalog = [...]`.
- **Exceptions in the configuration**: `[[tool.law.exception]]` in `pyproject.toml` (or `[[exception]]` in `law.toml`),
  `[tool.law.per-file-ignores]` as ruff spells them, `reach = "pragma"` for inline `# law: ignore[...]`, and
  `reach = "standing"` for a limit lifted on a path that grows; `law exceptions init` scaffolds what a project owes.
- **Engines**: tree, pattern (ast-grep), shape, members, profile, metric, graph, parity, and ruff, ty and tach as
  external engines, all normalised to one finding.
- **Fixes**: safe and unsafe; a module move or a class rename rewrites every absolute import of it, including tests and
  scripts outside the source roots; `symbolon.port-suffix` renames a port and every reference to it.
- New rules this release: `stratify.thin-kind`, `stratify.folder-kinds` (7 flat modules at most),
  `natures.entity-port`, `natures.provider-port`, `natures.companion-promotion`, `natures.dead-error`,
  `natures.middleware-hook`, `lexis.twin-entity`, and `symbolon.port-suffix` over every ports module.
- Severity can be lowered per rule (`--warn`, `[rules]`), and an adoption window reports pragmas as warnings until its
  date.

### Changed

- Seven rules tightened after an independent measure on code that did not shape them: 96% precision [93–97] over 430
  judged findings (`stratify.logic-companions`, `natures.door-tree`, `ost.ops-names`, `ost.ops-class`,
  `natures.src-layer`, `ost.public-section`, `ost.logic-in-class` for the `mcp/` and `worker/` doors).
- `symbolon.protocol-home` accepts the promoted ports, `logic/ports/<cat>.py` and `api/ports/<cat>.py`, where
  `natures.companion-promotion` sends them; there, as in `ports.py`, only Protocols stand.
- A tach configuration warning on stderr (`ModuleNotFound`) is read as configuration, not as an unknown fault.
- No macOS wheels: Linux x86_64 and aarch64 (manylinux 2_28) and the source distribution.

[Unreleased]: https://github.com/edamlabs/e-law/compare/v0.5.7...HEAD
[0.5.7]: https://github.com/edamlabs/e-law/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/edamlabs/e-law/compare/v0.5.4...v0.5.6
[0.5.4]: https://github.com/edamlabs/e-law/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/edamlabs/e-law/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/edamlabs/e-law/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/edamlabs/e-law/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/edamlabs/e-law/releases/tag/v0.5.0
