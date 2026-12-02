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

## `graph` — the import graph

```yaml
check:
  engine: graph
  aspect: cycle                       # orphan, edge, spread, serves
```

## `parity` — the names a class declares against the modules beside it

```yaml
check:
  engine: parity
  names: {class: "{Dir}State", of: attributes}
  entries: {beside: true, mirror: true}
  relation: names-in-entries
```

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
| `shape`, `members`, `profile`, `metric`, `graph`, `parity` | ✓ | — |
| `ruff`, `ty`, `tach` | ✓ | — |
