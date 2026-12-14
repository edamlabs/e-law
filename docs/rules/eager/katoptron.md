# KATOPTRON

The `eager` rules whose own set is KATOPTRON.

### `natures.domain-no-models-folder`

a domain folder holds its entities flat: `logic/domains/car/prequote.py`, never `logic/domains/car/models/prequote.py` — a `models/` level inside a domain says nothing `domains/` does not; drop it

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the modules move up one level and every importer follows; a name the parent already holds is the author's to settle |

=== "Passes"

    ```python title="src/pkg/logic/domains/car/models.py"
    class Coverage: ...
    ```

    ```python title="src/pkg/logic/domains/car/prequote.py"
    class Prequote: ...
    ```

=== "Breaks"

    ```python title="src/pkg/logic/domains/car/models/prequote.py"
    class Prequote: ...
    ```


### `natures.lifespan-mirror`

`api/lifespan/` mirrors the entities it opens: its first level is a layer (`providers`, `engines`, `processors`, `logic`…, as `<layer>.py` or `<layer>/`) or a name the project declares in `[tool.law.katoptron.lifespan] extra` (`base`, `root`); a module named for anything else is a piece of the root nobody can find

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | KATOPTRON, NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which entity a lifespan module opens is the author's to say |

=== "Passes"

    ```python title="src/pkg/api/lifespan/base.py"
    class ProviderStack: ...
    ```

    ```python title="src/pkg/api/lifespan/logic.py"
    def open_logic(): ...
    ```

    ```python title="src/pkg/api/lifespan/providers/base.py"
    def open_providers(): ...
    ```

    ```python title="src/pkg/api/lifespan/root.py"
    def seal(): ...
    ```

=== "Breaks"

    ```python title="src/pkg/api/lifespan/sealed.py"
    def seal(): ...
    ```


### `natures.model-own`

what one entity alone reads never sits in `models/`: a layer's model that only its own layer reads goes beside the entity that reads it, as its companion (`models.py`, `bank.py`); a layer's own module (`models/<layer>.py`), its common base and its state branch stay

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — which entity of the layer the model goes beside is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/lifespan.py"
    from pkg.models.engines import EnginesState
    ```

    ```python title="src/pkg/models/engines.py"
    class EnginesState: ...
    ```

    **Case 2**
    ```python title="src/pkg/models/providers/base.py"
    class ProviderSpec: ...
    ```

    ```python title="src/pkg/providers/drivers/http/driver.py"
    from pkg.models.providers.base import ProviderSpec
    ```

    **Case 3**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.memory.archive.find import Hit
    ```

    ```python title="src/pkg/logic/memory/archive/find.py"
    from pkg.models.logic.memory.archive.find import Hit, RankEntry
    ```

    ```python title="src/pkg/models/logic/memory/archive/find.py"
    ##### HIT #####


    class Hit: ...


    ##### RANK ENTRY #####


    class RankEntry: ...
    ```

    **Case 4**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.memory.archive.found import Found
    ```

    ```python title="src/pkg/logic/memory/archive/find.py"
    from pkg.models.logic.memory.archive.found import Found
    from pkg.models.logic.memory.archive.hit import Hit
    ```

    ```python title="src/pkg/models/logic/memory/archive/found.py"
    from pkg.models.logic.memory.archive.hit import Hit


    class Found:
        hits: "tuple[Hit, ...]"
    ```

    ```python title="src/pkg/models/logic/memory/archive/hit.py"
    from pkg.models.logic.memory.archive.rank import Rank


    class Hit:
        rank: Rank | None = None
    ```

    ```python title="src/pkg/models/logic/memory/archive/rank.py"
    class Rank: ...
    ```

    **Case 5**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.answer.page import Page
    ```

    ```python title="src/pkg/models/logic/answer/hit.py"
    class Hit: ...
    ```

    ```python title="src/pkg/models/logic/answer/miss.py"
    class Miss: ...
    ```

    ```python title="src/pkg/models/logic/answer/page.py"
    from pydantic import RootModel

    from pkg.models.logic.answer.result import Result


    class Page(RootModel[list[Result]]): ...
    ```

    ```python title="src/pkg/models/logic/answer/result.py"
    from pkg.models.logic.answer.hit import Hit
    from pkg.models.logic.answer.miss import Miss

    Result = Hit | Miss
    ```

    **Case 6**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.tree.branch import Branch
    ```

    ```python title="src/pkg/models/logic/tree/branch.py"
    import pkg.models.logic.tree.node as node


    class Branch:
        nodes: list[node.Node]
    ```

    ```python title="src/pkg/models/logic/tree/node.py"
    from pkg.models.logic.tree.branch import Branch

    type Child = Branch | None


    class Node:
        child: Child
    ```

    **Case 7**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.ingest.aivo import AivoIngest
    ```

    ```python title="src/pkg/models/logic/ingest/aivo.py"
    import msgspec

    from pkg.models.logic.ingest.common import IngestCommon


    class AivoIngest(IngestCommon, frozen=True, tag="aivo"): ...
    ```

    ```python title="src/pkg/models/logic/ingest/common.py"
    from pkg.models.logic.ingest.sensitivity import Sensitivity


    class IngestCommon:
        sensitivity: Sensitivity
    ```

    ```python title="src/pkg/models/logic/ingest/sensitivity.py"
    class Sensitivity: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/lifespan.py"
    from pkg.models.api.limits import LIMIT
    ```

    ```python title="src/pkg/models/api/limits.py"
    LIMIT = 3
    ```

    **Case 2**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.memory.archive.hit import Hit
    ```

    ```python title="src/pkg/logic/memory/archive/find.py"
    from pkg.models.logic.memory.archive.entry import RankEntry
    from pkg.models.logic.memory.archive.hit import Hit
    ```

    ```python title="src/pkg/models/logic/memory/archive/entry.py"
    class RankEntry: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/hit.py"
    class Hit: ...
    ```

    **Case 3**
    ```python title="src/pkg/api/routes.py"
    from pkg.models.logic.memory.archive.hit import Hit
    ```

    ```python title="src/pkg/models/logic/memory/archive/hit.py"
    from pkg.models.logic.memory.archive.rank import Rank


    class Hit:
        def ranked(self) -> Rank: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/rank.py"
    class Rank: ...
    ```


### `natures.models-layer`

the first level of `models/` is a layer's own, `models/<layer>.py` or `models/<layer>/` (providers, engines, processors, infra, ops, logic, api, cli, worker, mcp, and those the project adds in `[tool.law.profiles.model] categories`), or `shared/` — a port's values live under the layer it serves (`models/providers/<category>.py`), never `models/ports/`; a model more than one major entity reads goes to `models/shared/<name>.py`, named for the entity the layers have in common, and a folder `shared/<name>/` only past the measure

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layers read the model, and the name of the entity they have in common, are the author's to say |

=== "Passes"

    ```python title="src/pkg/models/logic/tools.py"
    class ToolsState: ...
    ```

    ```python title="src/pkg/models/processors.py"
    class ProcessorsState: ...
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    class Edition: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/models/edition.py"
    class Edition: ...
    ```

    **Case 2**
    ```python title="src/pkg/models/catalog/edition.py"
    class Edition: ...
    ```

    **Case 3**
    ```python title="src/pkg/models/product/line.py"
    class Line: ...
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    class Edition: ...
    ```


### `natures.ports-layer`

the first level of `ports/` is a layer the ports serve (providers, engines, processors, infra, ops, logic, api, cli, worker, mcp, and those the project adds in `[tool.law.profiles.port] categories`), as `<layer>.py` or `<layer>/`: never a capability or a brand at the root (`ports/database.py` goes to `ports/providers/store.py`)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layer a port serves is read from who imports it |

=== "Passes"

    ```python title="src/pkg/ports/engines.py"
    class EnginePort: ...
    ```

    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    class DatabasePort: ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/shared/value.py"
    class ValuePort: ...
    ```


### `natures.shared-serves`

a shared model says at the top how many entities of the project it serves: its docstring ends `Serves <n> entities: a, b.`, the entities that read it (the folder right under the source package; `models/` and `ports/` serve, they are never served; each module counted by its own importers, a package of `shared/` no unit: a module no layer but one reads is not shared, and a count copied across a package is false)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `graph` |
| Fix | `safe` |

=== "Passes"

    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 2 entities: engines, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition."""

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 3 entities: engines, models, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 3**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 3 entities: engines,
    models, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 4**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog.edition import Edition
    from pkg.models.shared.catalog.scan import Scan
    ```

    ```python title="src/pkg/models/shared/catalog/edition.py"
    """The edition.

    Serves 2 entities: engines, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/models/shared/catalog/scan.py"
    """The scan.

    Serves 2 entities: engines, processors.
    """

    class Scan: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog.edition import Edition
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition."""

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 3 entities: engines,
    models, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 2 entities: engines, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    """The catalogue's edition.

    Serves 2 entities: engines, processors.
    """

    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```


### `natures.shared-spread`

a model in `models/shared/`, each module alone (a package of it is no unit), is read by more than one layer (engines, processors, providers, logic, api, cli): what one layer reads belongs in `models/<layer>.py`, or beside its entity

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — which layer or entity the model belongs to, and whether a second layer should read it, are the author's design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/models/shared/catalog.py"
    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog.edition import Edition
    ```

    ```python title="src/pkg/models/shared/catalog/edition.py"
    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog.edition import Edition
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    from pkg.models.shared.catalog.edition import Edition
    ```

    ```python title="src/pkg/models/shared/catalog/edition.py"
    class Edition: ...
    ```

    ```python title="src/pkg/models/shared/catalog/scan.py"
    class Scan: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog.scan import Scan
    ```

    **Case 2**
    ```python title="src/pkg/models/shared/catalog.py"
    class Edition: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    from pkg.models.shared.catalog import Edition
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    from pkg.models.shared.catalog import Edition
    ```

    **Case 3**
    ```python title="src/pkg/models/shared/catalog.py"
    class Edition: ...
    ```


### `ost.model-state-mirrors-tree`

a layer's state branch in `models/` names only what exists in the tree it mirrors: each attribute of `<Dir>State` in `models/<layer>/<path>/state.py` is a module or a folder of `<layer>/<path>/`, never a ghost branch

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `warning` |
| Engine | `parity` |
| Fix | none — a ghost branch is a module not yet written or a name gone stale, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/state.py"
    class MemoryState:
        archive: ArchiveState
    ```

    **Case 2**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/logic/memory/archive/ingest.py"
    class IngestRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/state.py"
    class ArchiveState:
        find: FindRunner
        ingest: IngestRunner
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/state.py"
    class ArchiveState:
        find: FindRunner
        ghost: GhostRunner
    ```

    **Case 2**
    ```python title="src/pkg/models/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/state.py"
    class ArchiveState:
        find: FindRunner
    ```


### `ost.tests-mirror-src`

the tests mirror the source tree: a unit or integration test lives where its module does, `tests/<tier>/<pkg>/a/test_b.py` for `src/<pkg>/a/b.py`, its stem the module's own — `test_b_extra.py` names no module, its scenarios are tests of `test_b.py` (a project allows the exceptions in `[tool.law.profiles.test] exempt = [...]`; a parity or gate test, `test_parity`, `test_dead`, `test_categories`, `test_purity`, `test_contract`, `test_imports`, mirrors nothing)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the test moves, is renamed or tests a module that was never written is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/blob/gcs.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/providers/drivers/blob/test_contract.py"
    async def test_contract_every_brand_meets_the_port(): ...
    ```

    **Case 2**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/test_b.py"
    async def test_b() -> None: ...
    ```

    **Case 3**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/integration/pkg/a/test_b.py"
    async def test_b() -> None: ...
    ```

    ```python title="tests/unit/pkg/a/test_b.py"
    async def test_b_extra() -> None: ...
    ```

    **Case 4**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/unit/gates/test_engine.py"
    async def test_engine() -> None: ...
    ```

    ```python title="tests/unit/pkg/a/confmodels.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/conftest.py"
    x = 1
    ```

    ```python title="tests/unit/test_taxonomy.py"
    async def test_taxonomy() -> None: ...
    ```

    **Case 5**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/acceptance/pkg/anything/test_whole.py"
    async def test_whole() -> None: ...
    ```

    **Case 6**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/api/lifespan/test_parity.py"
    async def test_parity() -> None: ...
    ```

    ```python title="tests/unit/pkg/systems/kanon/test_categories.py"
    async def test_categories() -> None: ...
    ```

    ```python title="tests/unit/pkg/test_dead.py"
    async def test_dead() -> None: ...
    ```

    ```python title="tests/unit/pkg/test_imports.py"
    async def test_imports_absolute() -> None: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/test_b_extra.py"
    async def test_b_extra() -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/test_gone.py"
    async def test_gone() -> None: ...
    ```

    **Case 3**
    ```python title="src/pkg/a/b.py"
    x = 1
    ```

    ```python title="tests/integration/pkg/z/test_b.py"
    async def test_b() -> None: ...
    ```

    **Case 4**
    ```python title="src/pkg/a/c/d.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/test_c_d.py"
    async def test_c_d() -> None: ...
    ```

    **Case 5**
    ```python title="src/pkg/a/c/d.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/a/test_c.py"
    async def test_c() -> None: ...
    ```


### `stratify.contract-unit`

a file of the business contract, `models/logic/<path>/`, holds one unit — one class a file — but a parity fold: several units are folded in one file only when it is the twin of the use case it serves (`models/logic/<path>/<stem>.py` beside `logic/<path>/<stem>.py` or the package `logic/<path>/<stem>/`), the file stays within 16 units and 500 lines, and each class sits under its own `##### <UNIT> #####` header, named as its strict file would be, with no function beside them

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | KATOPTRON, OST |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — a split into one file a unit, or the sections and the twin a fold needs: the author's to choose |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/models/logic/memory/archive/hit.py"
    class Hit: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/query.py"
    class Query: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/logic/memory/archive/ingest.py"
    class IngestRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/find.py"
    """The contract of find."""

    ##### HIT #####


    class Hit: ...


    ##### QUERY #####


    class Query: ...


    ##### RANK ENTRY #####


    class RankEntry: ...


    ##### PAGE #####


    class Page: ...


    ##### FILTER #####


    class Filter: ...


    ##### SORT #####


    class Sort: ...


    ##### CURSOR #####


    class Cursor: ...


    ##### SCORE #####


    class Score: ...


    ##### FACET #####


    class Facet: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/ingest.py"
    ##### SOURCE #####


    class Source: ...


    ##### CHUNK #####


    class Chunk: ...


    ##### BATCH #####


    class Batch: ...


    ##### RECEIPT #####


    class Receipt: ...


    ##### ERROR #####


    class Error: ...


    ##### LABEL #####


    class Label: ...


    ##### SPAN #####


    class Span: ...


    ##### TENANT #####


    class Tenant: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/find.py"
    ##### HIT #####


    class Hit: ...


    ##### QUERY #####


    class Query: ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/memory/archive/retriever/graph.py"
    class RetrieverGraph: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/retriever.py"
    ##### HIT #####


    class Hit: ...


    ##### QUERY #####


    class Query: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/models/logic/memory/archive/find.py"
    class Hit: ...


    class Query: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/batch.py"
    class Batch: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/chunk.py"
    class Chunk: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/error.py"
    class Error: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/find.py"
    ##### HIT #####


    class Hit: ...


    class Query: ...


    ##### RANK ENTRY #####


    class RankEntry: ...


    ##### PAGE #####


    class Page: ...


    ##### FILTER #####


    class Filter: ...


    ##### SORT #####


    class Sort: ...


    ##### CURSOR #####


    class Cursor: ...


    ##### SCORE #####


    class Score: ...


    ##### FACET #####


    class Facet: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/ingest.py"
    class Source: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/label.py"
    class Label: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/receipt.py"
    class Receipt: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/span.py"
    class Span: ...
    ```

    ```python title="src/pkg/models/logic/memory/archive/tenant.py"
    class Tenant: ...
    ```

