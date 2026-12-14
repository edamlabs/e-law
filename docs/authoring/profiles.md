# Profiles and sets

## Profiles: the kinds of entity

A profile says where a kind of entity lives and what it is; the rules judge kinds by name.

```yaml
# profiles/natures.yml
- kind: driver
  home: ["src/*/providers/drivers/*/*.py", "src/*/providers/drivers/*/*/driver.py"]
  suffix: Driver                             # its entity classes end in it
  methods: [__aenter__, __aexit__, health]   # what each has
  thresholds: {lines: 500, companions: 3, cap: 20}
  companions: [models, ports, wires, auth, bank, vendor, base, handle, nodes]
  categories: [store, model, speech, document, search, queue, observe, gate, notify, secret, compute, media, http, peer]
```

A project tunes a profile; what it declares **extends** the catalog's lists, and `line` names its own port:

```toml
[tool.law.profiles.driver]
categories = ["insurer"]                     # the house's 14, plus this
line = ["shop.ports.providers.base.ProviderPort"]
thresholds = {lines = 400}
```

```bash
law profile driver     # the effective profile: each entry from the default or the project
```

Two keys name a kind's entities and its family:

```yaml
- kind: piece
  home: ["src/*/logic/state/channels/**/*.py"]
  base: Piece                   # an entity writes Piece among its own direct bases; no surname asked
  shared: [models]              # the companions a family of pieces shares, not its base.py
```

`base` names entities by what they descend from directly (bare or dotted), alone or beside `suffix`; a kind that names
its entities names them in its home for every companions rule, whatever kind the rule judges by. `shared` lets
`natures.entity-sibling` accept a companion several entities of the kind read. A project declares a kind of its own in
its configuration, with the same keys: see the configuration guide, "A project's own kinds".

## Sets: the named groups of the law

A rule's `set` tag names the part of the law it belongs to; a catalog registers its sets, and `law coverage --by set`
counts them. Two sets name the two ways a tree is cut:

- **KATOPTRON** (mirror) — a tree cut by the entity it serves: `models/`, `ports/`, `api/lifespan/`, `tests/`.
  `[tool.law.katoptron.<tree>] extra = [...]` adds names beyond the mirrored entities.
- **GENOS** (kind) — a tree cut by a closed list of categories: `providers/drivers/`, `providers/adapters/`, `ops/`.
  `[tool.law.genos.<tree>] {cap, categories}` adds categories and bounds them.

A rule may carry its own set and a tree's: `set: [NATURES, GENOS]`.
