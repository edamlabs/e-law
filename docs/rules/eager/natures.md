# NATURES

The `eager` rules whose own set is NATURES.

### `natures.companion-promotion`

ports is one a main entity: a companion is right by default, but when more than 80% of an infrastructure's categories (the folders right under logic/ or api/) hold a ports.py at any depth or an entity that needs one, ports leaves them and opens as the infrastructure's own entity, `<infra>/ports/<category>.py`, one module a category — the root's form (`ports/{engines,processors}.py`); models and bank stay companions at the depth they serve; at or under 80% both forms stand, never mixed

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the move merges each category's Protocols into one module and rewrites their importers; not built yet |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/models.py"
    class Reply: ...
    ```

    ```python title="src/pkg/logic/ports/agents.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/ports/tools.py"
    from typing import Protocol


    class ToolPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/tools/find.py"
    class FindTool:
        def run(self) -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/ports.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

    ```python title="src/pkg/logic/domains/models.py"
    class Quote: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/ports.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/graphs/aivo.py"
    class AivoGraph:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/tools/show/ports.py"
    from typing import Protocol


    class ToolPort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/ports/agents.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/ports/billing.py"
    from typing import Protocol


    class BillPort(Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

    ```python title="src/pkg/logic/domains/models.py"
    class Quote: ...
    ```

    ```python title="src/pkg/logic/forms/models.py"
    class Form: ...
    ```

    ```python title="src/pkg/logic/ports/agents.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/tools/ports.py"
    from typing import Protocol


    class ToolPort(Protocol): ...
    ```


### `natures.context-edge`

asgi-correlation-id is the HTTP edge's adapter: only infra/context and api/middlewares/correlation import it; the rest reads the turn from infra/context

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — what the reader needs from the turn has to exist on infra/context before the import can go |

=== "Passes"

    **Case 1**
    ```python
    from pkg.infra.context import TurnContext
    ```

    **Case 2**
    ```python title="src/pkg/api/middlewares.py"
    from asgi_correlation_id import CorrelationIdMiddleware
    ```

=== "Breaks"

    **Case 1**
    ```python
    from asgi_correlation_id import correlation_id
    ```

    **Case 2**
    ```python
    from asgi_correlation_id.middleware import CorrelationIdMiddleware
    ```

    **Case 3**
    ```python
    import asgi_correlation_id
    ```


### `natures.declared-dependency`

a module imports only the modules its tach.toml entry names in depends_on

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — whether the dependency is declared or the import moves is a design decision on the layer map |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers_explicit_depends_on = true

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers_explicit_depends_on = true

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []
    ```


### `natures.declared-module-external`

a module imports a third-party package only when its tach.toml entry names it in depends_on_external

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — whether the module may meet that package is a decision on its nature |

=== "Passes"

    ```python title="pyproject.toml"
    [project]
    name = "pkg"
    version = "0"
    dependencies = ["requests"]
    ```

    ```python title="src/pkg/a.py"
    import requests
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []
    depends_on_external = ["requests"]
    ```

=== "Breaks"

    ```python title="pyproject.toml"
    [project]
    name = "pkg"
    version = "0"
    dependencies = ["requests"]
    ```

    ```python title="src/pkg/a.py"
    import requests
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []
    depends_on_external = ["httpx"]
    ```


### `natures.door-decorator`

a command is registered where the tree is built, never by decorator: a handler is a plain function and `<door>/app.py` calls `app.command(handler)`; `@<app>.command` registers by import side effect, on a module-level app (law 16, explicit registration over decorators)

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the registration moves to the builder, and which tree and which group the handler joins is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/cli/commands/serve.py"
    def serve() -> None: ...
    ```

    **Case 2**
    ```python
    @render.register
    def text(node: Text) -> str: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/cli/commands/catalog.py"
    @catalog.command
    def show() -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/cli/commands/catalog.py"
    @catalog.command(name='list')
    def items() -> None: ...
    ```

    **Case 3**
    ```python title="src/pkg/cli/app.py"
    @app.default
    def run() -> None: ...
    ```


### `natures.door-root`

`api/` is the HTTP door, a closed set — app.py, deps.py, models/, ports/, lifespan/, middlewares/, router/, docs.py, security.py, and those the project adds in `[tool.law.profiles.api] categories`; anything else belongs to a layer, or is a new piece of the door declared first

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layer a stray door module belongs to, or whether it is a new piece of the door, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/app.py"
    APP = 1
    ```

    ```python title="src/pkg/api/lifespan/providers/drivers.py"
    ROOT = 1
    ```

    ```python title="src/pkg/api/middlewares/stack.py"
    STACK = 1
    ```

    ```python title="src/pkg/api/router/health.py"
    ROUTE = 1
    ```

    **Case 2**
    ```python title="src/pkg/api/sockets/chat.py"
    SOCKET = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/helpers.py"
    def run(): ...
    ```

    **Case 2**
    ```python title="src/pkg/api/stuff/store.py"
    class Store: ...
    ```


### `natures.door-tree`

a door's tree is built by one function in its own layer, `<door>/app.py` (`def build() -> App`), as `api/app.py` builds the server: a framework app constructed anywhere else (the entry `main.py`, a command module's `catalog = App(...)`) is a tree built by import side effect, out of its layer; build it in `<door>/app.py` and register a group's commands there

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — moving a tree into its builder reaches every command registered on it and every entry that runs it: a design move |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/cli.py"
    from cyclopts import App


    def build() -> App:
        return App(name='pkg')
    ```

    **Case 2**
    ```python title="src/pkg/systems/tagui/cli/app.py"
    from cyclopts import App

    app = App(name='tagui')
    ```

    **Case 3**
    ```python title="src/pkg/cli/app.py"
    from cyclopts import App

    from pkg.cli.commands.serve import serve


    def build() -> App:
        app = App(name='pkg')
        app.command(serve)
        return app
    ```

    **Case 4**
    ```python title="src/pkg/main.py"
    from pkg.cli.app import build


    def main() -> None:
        build()()
    ```

    **Case 5**
    ```python title="src/pkg/api/app.py"
    from fastapi import FastAPI

    app = FastAPI()
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/main.py"
    from cyclopts import App


    def main() -> None:
        app = App(name='pkg')
        app()
    ```

    **Case 2**
    ```python title="src/pkg/cli/commands/catalog.py"
    import cyclopts

    catalog = cyclopts.App(name='catalog')
    ```


### `natures.engine-alone`

a layer of entities has no family folder: a folder of `engines/` is one engine's package — lift each independent engine to the layer's root (`engines/<name>.py`, or its package), and one a sibling alone builds or receives becomes that sibling's node (`nodes/<name>.py`, class `<Name>Node`)

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which class is the entity and which the node is the author's design |

=== "Passes"

    ```python title="src/pkg/engines/command/engine.py"
    class CommandEngine: ...
    ```

    ```python title="src/pkg/engines/command/nodes/search.py"
    class SearchNode: ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/command/call.py"
    class CommandEngine: ...
    ```

    ```python title="src/pkg/engines/command/search.py"
    class SearchEngine: ...
    ```


### `natures.engine-async`

an engine's `run` is `async def`: an engine makes something happen through drivers whose ports are awaited, so the method that drives them is a coroutine the caller awaits, and a sync one blocks the loop

| | |
|---|---|
| Law | 14 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `profile` |
| Fix | none — turning a method into a coroutine changes every caller, and which awaited call it makes is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/command.py"
    class CommandEngine:
        async def run(self, terms: str) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine:
        async def get(self, key: str) -> str: ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/lock.py"
    class LockBase:
        async def run(self) -> None: ...


    class LockEngine(LockBase): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/command.py"
    class CommandEngine:
        def run(self, terms: str) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/lock.py"
    class LockBase:
        def run(self) -> None: ...


    class LockEngine(LockBase): ...
    ```


### `natures.engine-folder`

a first-level folder of `engines/` is an entity's package: it holds `engine.py`, never a group of engines — lift each to the layer's root

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module holds the entity, and where the others go, is the author's design |

=== "Passes"

    ```python title="src/pkg/engines/ocr/engine.py"
    class OCREngine: ...
    ```

    ```python title="src/pkg/engines/ocr/models.py"
    class OCRMedia: ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/agents/ocr.py"
    class OCREngine: ...
    ```

    ```python title="src/pkg/engines/agents/summary.py"
    class SummaryEngine: ...
    ```


### `natures.engine-present`

an engine's or a processor's module holds it: a class ending in Engine under engines/, in Processor under processors/

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — a module with no engine or processor is moved or merged, and only its author knows where it belongs |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/ingest/graph.py"
    class IngestStep: ...


    class IngestProcessor: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/ingest/models.py"
    class IngestResult: ...
    ```

    **Case 4**
    ```python title="src/pkg/engines/state.py"
    class EnginesState: ...
    ```

    **Case 5**
    ```python title="src/pkg/processors/ingest/ports.py"
    class IngestView(Protocol): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/agents/summary.py"
    class SummaryAgent: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/doc.py"
    class DocEngine: ...
    ```


### `natures.engine-surname`

every class of an engine's or a processor's module ends in its nature, Engine under engines/, Processor under processors/: a class beside an entity carries its surname, or lives in models.py

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `profile` |
| Fix | none — a rename rewrites every importer, and a value type belongs in the package's models.py |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...


    class TieredCacheEngine(CacheEngine): ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadNode: ...
    ```

    **Case 4**
    ```python title="src/pkg/processors/scan/ports.py"
    class ScanResult(Struct): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/command/search.py"
    class SearchResult: ...


    class SearchEngine: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/mask.py"
    class MaskEngine: ...
    ```


### `natures.entity-declared`

every entity is declared: a class that bears a nature's surname (Engine, Processor, Runner, Driver, Adapter, Port) and a folder under a layer's root (engines, processors, providers/drivers, providers/adapters, ports, logic, api, mcp) is listed in the project's registry of entities, which the exceptions' seal signs; a new one waits for its owner, and a listed one that is gone leaves the registry

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `entity` |
| Fix | none — approving an entity is the owner's decision, written into the registry and signed again |

=== "Passes"

    **Case 1**
    ```python title="law.toml"
    [entities]
    classes = ["VaultEngine"]
    folders = ["src/pkg/engines/vault"]
    ```

    ```python title="src/pkg/engines/vault/engine.py"
    class VaultEngine:
        async def run(self): ...
    ```

    **Case 2**
    ```python title="law.toml"
    [entities]
    folders = ["src/pkg/logic/memory/recall"]
    ```

    ```python title="src/pkg/logic/memory/recall/models.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/cache.py"
    class Cache: ...

    class CacheKey: ...
    ```

    **Case 4**
    ```python title="law.toml"
    [entities]
    classes = ["StorePort"]
    ```

    ```python title="src/pkg/ports/store.py"
    @runtime_checkable
    class StorePort(Protocol): ...
    ```

    **Case 5**
    ```python title="tests/unit/pkg/engines/vault/test_engine.py"
    class FakeEngine: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine:
        async def run(self): ...
    ```

    **Case 2**
    ```python title="law.toml"
    [entities]
    classes = []
    ```

    ```python title="src/pkg/engines/vault/models.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="law.toml"
    [entities]
    folders = ["src/pkg/logic/memory"]
    ```

    ```python title="src/pkg/logic/memory/recall/models.py"
    class Row: ...
    ```

    **Case 4**
    ```python title="law.toml"
    [entities]
    classes = ["GoneEngine"]
    ```

    ```python title="src/pkg/engines/cache.py"
    class Cache: ...
    ```

    **Case 5**
    ```python title="law.toml"
    [entities]
    folders = ["src/pkg/engines/gone"]
    ```

    ```python title="src/pkg/engines/cache.py"
    class Cache: ...
    ```

    **Case 6**
    ```python title="src/pkg/providers/drivers/store/psycopg.py"
    @final
    class PsycopgStoreDriver: ...
    ```


### `natures.entity-line`

an entity descends from its layer's port: `class CatalogProcessor(Processor[[str], str])`, an Engine from the port of engines; judged for a kind whose port the project names, `[profiles.processor] line = ["<pkg>.ports.base.processor.Processor"]` in law.toml, and silent where it names none; the generic parameters are the author's to write

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — which port an entity descends from, and the generic parameters it gives it, are the author's design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/catalog.py"
    from typing import Protocol


    class CatalogProcessor(Protocol[[str], str]):
        async def run(self, text): ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/ingest/processor.py"
    from typing import Protocol


    class GraphProcessor(Protocol): ...


    class IngestProcessor(GraphProcessor): ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/cache.py"
    from typing import Protocol


    class CacheEngine(Protocol): ...


    class TieredCacheEngine(CacheEngine): ...
    ```

    **Case 4**
    ```python title="src/pkg/engines/cache.py"
    class Row: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/catalog.py"
    class CatalogProcessor:
        async def run(self, text): ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/catalog.py"
    class Other: ...


    class CatalogProcessor(Other): ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine:
        async def run(self): ...
    ```


### `natures.entity-port`

an entity of logic/ descends from its category's contract: a class bearing its category's surname (the folder in the singular: agents → Agent, checks → Check) subclasses a port of a ports module, the base of a base.py in its folder or above, or a library's base — a class with conduct (a method beyond the dunders) always, a class that only declares data once a sibling of its folder does; meeting a port by shape alone is not enough, whether it has no base or is never declared its subclass (a class holding every member of the `<Name>Port` Protocol of a ports module above it, `Item` for `ItemPort`, is a finding): subclass it, and where it is missing create it in the category's ports.py or base.py

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which port or base the entity takes, and creating it when missing, is design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/agents/base.py"
    from pkg.logic.agents.ports import AgentPort


    class LineAgent(AgentPort):
        async def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/car.py"
    from pkg.logic.agents.base import LineAgent


    class CarAgent(LineAgent):
        async def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/ports.py"
    from typing import Protocol


    class AgentPort(Protocol):
        async def run(self) -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/introspection/checks/figures.py"
    from pkg.logic.middlewares.introspection.ports import CheckPort


    class FiguresCheck(CheckPort):
        def run(self) -> bool: ...
    ```

    ```python title="src/pkg/logic/middlewares/introspection/ports.py"
    from typing import Protocol


    class CheckPort(Protocol):
        def run(self) -> bool: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/cards/accept.py"
    from pydantic import BaseModel


    class AcceptCard(BaseModel):
        def total(self) -> int: ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/agents/models.py"
    class AgentReply:
        def text(self) -> str: ...
    ```

    ```python title="src/pkg/logic/agents/plain.py"
    class Reply:
        def text(self) -> str: ...
    ```

    **Case 5**
    ```python title="src/pkg/logic/graphs/aivo.py"
    from somelib import Graph


    class AivoGraph(Graph):
        def run(self) -> None: ...
    ```

    **Case 6**
    ```python title="src/pkg/logic/agents/graph.py"
    class GraphAgent:
        name: str
    ```

    **Case 7**
    ```python title="src/pkg/logic/ask/item.py"
    from pkg.logic.ask.ports import ItemPort


    class Item(ItemPort):
        name: str
    ```

    ```python title="src/pkg/logic/ask/ports.py"
    from typing import Protocol


    class ItemPort(Protocol):
        name: str
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        async def run(self) -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/introspection/checks/figures.py"
    class FiguresCheck:
        def run(self) -> bool: ...
    ```

    ```python title="src/pkg/logic/middlewares/introspection/ports.py"
    from typing import Protocol


    class CheckPort(Protocol):
        def run(self) -> bool: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/graphs/aivo.py"
    from pkg.logic.graphs.helper import Helper


    class AivoGraph(Helper):
        def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/graphs/helper.py"
    class Helper: ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/agents/base.py"
    from pkg.logic.agents.ports import AgentPort


    class LineAgent(AgentPort):
        async def run(self) -> None: ...
    ```

    ```python title="src/pkg/logic/agents/graph.py"
    class GraphAgent:
        name: str
    ```

    ```python title="src/pkg/logic/agents/ports.py"
    from typing import Protocol


    class AgentPort(Protocol):
        async def run(self) -> None: ...
    ```

    **Case 5**
    ```python title="src/pkg/logic/ask/item.py"
    class Item:
        name: str
    ```

    ```python title="src/pkg/logic/ask/ports.py"
    from typing import Protocol


    class ItemPort(Protocol):
        name: str
    ```


### `natures.entry-alone`

the entry module holds the entry function and nothing else: `src/<pkg>/main.py` is `def main()`, which runs what its door's `app.py` builds; a builder, a handler or a class there is logic out of its layer

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — where the builder or the handler goes (`<door>/app.py`, `<door>/commands/`) is the author's to say |

=== "Passes"

    ```python title="src/pkg/main.py"
    from pkg.cli.app import build


    def main() -> None:
        build()()
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/main.py"
    def build() -> App: ...


    def main() -> None:
        build()()
    ```

    **Case 2**
    ```python title="src/pkg/main.py"
    class Door: ...


    def main() -> None: ...
    ```


### `natures.ignore-reason`

a tach-ignore says why, between parentheses

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — the reason is a judgment only its author can write |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg import b  # tach-ignore(legacy) pkg.b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg import b  # tach-ignore pkg.b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```


### `natures.infra-root`

`infra/` is a closed set of cross-cutting modules — config/, errors.py, claw.py, context.py, logger.py, opened.py, retry.py, settings.py, and those the project adds in `[tool.law.profiles.infra] categories`; anything else belongs to a layer, or is a new piece declared first

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layer a stray infra module belongs to, or whether it is a new cross-cutting piece, is the author's to say |

=== "Passes"

    ```python title="src/pkg/infra/config/base.py"
    class BaseSettings: ...
    ```

    ```python title="src/pkg/infra/errors.py"
    class AppError(Exception): ...
    ```

    ```python title="src/pkg/infra/logger.py"
    LOGGER = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/infra/helpers.py"
    def run(): ...
    ```

    **Case 2**
    ```python title="src/pkg/infra/cache/store.py"
    class Store: ...
    ```


### `natures.layer-order`

layers look only down: a module never imports a module of a higher layer

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — the code that reaches up has to move down, or what it reaches has to be handed in from above |

=== "Passes"

    ```python title="src/pkg/core.py"
    x = 1
    ```

    ```python title="src/pkg/ui.py"
    from pkg import core
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers = ["ui", "core"]

    [[modules]]
    path = "pkg.ui"
    layer = "ui"
    depends_on = ["pkg.core"]

    [[modules]]
    path = "pkg.core"
    layer = "core"
    depends_on = ["pkg.ui"]
    ```

=== "Breaks"

    ```python title="src/pkg/core.py"
    from pkg import ui
    ```

    ```python title="src/pkg/ui.py"
    x = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers = ["ui", "core"]

    [[modules]]
    path = "pkg.ui"
    layer = "ui"
    depends_on = ["pkg.core"]

    [[modules]]
    path = "pkg.core"
    layer = "core"
    depends_on = ["pkg.ui"]
    ```


### `natures.logic-no-wire`

in `logic/`, data is native Python or pydantic, consonant with the graph runtime: `msgspec` and its wire encoding belong to the adapter at the door, never inside the business

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the value becomes pydantic or plain Python, and its encoding moves to the adapter that sends it: the author's design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/forms/models.py"
    from pydantic import BaseModel


    class Answer(BaseModel): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/gate/agui/wires.py"
    import msgspec


    class EventWire(msgspec.Struct): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/forms/models.py"
    import msgspec


    class Answer(msgspec.Struct): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/state/sale.py"
    from msgspec import json
    ```


### `natures.logic-ports-only`

the logic meets the world through ports: never an engine, a driver or an adapter (tach's layer allows the import; this gate does not); an entity's own contract modules — its `models` and `ports` — are types, not the entity, and pass

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the port the logic should take may not exist, and the concretion has to be handed in at the root |

=== "Passes"

    **Case 1**
    ```python
    from pkg.engines.pipeline.models import Pipeline, Task
    ```

    **Case 2**
    ```python
    from pkg.engines.llm.ports import LLMPort
    ```

    **Case 3**
    ```python
    import pkg.engines.pipeline.models
    ```

    **Case 4**
    ```python
    from pkg.ports.issue import IssuePort
    ```

    **Case 5**
    ```python
    from pkg.ports.database import DatabasePort
    ```

    **Case 6**
    ```python
    from pkg.providers.state import ProvidersState
    ```

    **Case 7**
    ```python
    from pkg import models
    ```

=== "Breaks"

    **Case 1**
    ```python
    from pkg.engines.lock import LockEngine
    ```

    **Case 2**
    ```python
    from pkg.providers.drivers.database.psycopg import PsycopgDatabaseDriver
    ```

    **Case 3**
    ```python
    from pkg.providers.adapters.agui.stream import AGUIStreamAdapter
    ```

    **Case 4**
    ```python
    import pkg.engines.lock
    ```

    **Case 5**
    ```python
    from pkg import engines
    ```

    **Case 6**
    ```python
    from pkg.providers import drivers
    ```

    **Case 7**
    ```python
    from pkg.engines.pipeline.engine import PipelineEngine
    ```

    **Case 8**
    ```python
    from pkg.engines.llm import engine
    ```


### `natures.look-down`

layers look only down: `ports/` and `providers/` stand under engines, processors, logic and the doors, so they never import them — a value they share lives in `models/`, the bottom every layer reads

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — the shared value moves to models/, and its other readers follow; which module it is is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/models/shared/task.py"
    class Task: ...
    ```

    ```python title="src/pkg/providers/drivers/store/postgres.py"
    from pkg.models.shared.task import Task
    ```

    **Case 2**
    ```python title="src/pkg/engines/background/engine.py"
    from pkg.ports.providers.store import DatabasePort
    ```

    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/background/models.py"
    class Task: ...
    ```

    ```python title="src/pkg/ports/providers/store.py"
    from pkg.engines.background.models import Task
    ```

    **Case 2**
    ```python title="src/pkg/engines/background/models.py"
    class Task: ...
    ```

    ```python title="src/pkg/providers/drivers/store/postgres.py"
    from pkg.engines.background.models import Task
    ```


### `natures.models-floor`

`models/` is the floor every layer reads, values only: a model imports nothing of `state/`, `engines/`, `processors/`, `providers/`, `ports/`, `logic/`, `systems/` or the doors — a state branch names concretions and lives in `state/<layer>.py`, a port's values stay values

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — whether the value moves to the layer that names it, or the concretion it names is handed in through a port, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/models/processors.py"
    from pkg.models.shared.task import Task
    ```

    ```python title="src/pkg/models/shared/task.py"
    class Task: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache.py"
    from pkg.models.shared.task import Task
    ```

    ```python title="src/pkg/models/shared/task.py"
    class Task: ...
    ```

    ```python title="src/pkg/state/engines.py"
    from pkg.engines.cache import CacheEngine
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/models/engines.py"
    from pkg.engines.cache import CacheEngine
    ```

    **Case 2**
    ```python title="src/pkg/models/shared/task.py"
    from pkg.state.engines import EnginesState
    ```

    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    **Case 3**
    ```python title="src/pkg/models/providers/store.py"
    from pkg.ports.providers.store import DatabasePort
    ```

    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```


### `natures.no-banned-third-party`

a package the house refuses is never imported: configuration is read by `pydantic-settings` at the composition root, never by `python-dotenv` or `dynaconf`

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — the cluster that holds the values, and the settings class that reads them, are the author's to write |

=== "Passes"

    ```python title="src/pkg/infra/settings.py"
    from pydantic_settings import BaseSettings


    class Settings(BaseSettings): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/infra/settings.py"
    from dotenv import load_dotenv

    load_dotenv()
    ```

    **Case 2**
    ```python title="src/pkg/infra/settings.py"
    import dynaconf

    settings = dynaconf.Dynaconf()
    ```


### `natures.no-cycle`

the modules' dependencies form no cycle

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — which edge of the cycle goes is a layout decision: a cycle is a layout bug |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    forbid_circular_dependencies = true

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    from pkg import a
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    forbid_circular_dependencies = true

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = ["pkg.a"]
    ```


### `natures.no-forbidden-dependency`

a module never imports what its tach.toml entry forbids in cannot_depend_on

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — the forbidden import has to be replaced by the port or the module the boundary allows |

=== "Passes"

    ```python title="src/pkg/a.py"
    x = 1
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers_explicit_depends_on = true

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]
    cannot_depend_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]
    layers_explicit_depends_on = true

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]
    cannot_depend_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    ```


### `natures.no-forbidden-external`

a module never imports a third-party package its tach.toml entry forbids in cannot_depend_on_external

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — the package has to be reached through the provider that owns it |

=== "Passes"

    ```python title="pyproject.toml"
    [project]
    name = "pkg"
    version = "0"
    dependencies = ["httpx"]
    ```

    ```python title="src/pkg/a.py"
    import httpx
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []
    cannot_depend_on_external = ["requests"]
    ```

=== "Breaks"

    ```python title="pyproject.toml"
    [project]
    name = "pkg"
    version = "0"
    dependencies = ["requests"]
    ```

    ```python title="src/pkg/a.py"
    import requests
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []
    cannot_depend_on_external = ["requests"]
    ```


### `natures.no-import-cycle`

modules import one another round: layers look only down, and a cycle is a layout bug fixed in the tree, never an import hidden in a function

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — breaking a cycle moves code between modules: which one yields is a design decision |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    import pkg.c
    ```

    ```python title="src/pkg/c.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/a.py"
    from typing import TYPE_CHECKING

    if TYPE_CHECKING:
        from pkg.b import B
    ```

    ```python title="src/pkg/b.py"
    from pkg.a import A
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    from pkg.a import A
    ```

    **Case 2**
    ```python title="src/pkg/a.py"
    import pkg.b
    ```

    ```python title="src/pkg/b.py"
    from pkg.c import C
    ```

    ```python title="src/pkg/c.py"
    def run() -> None:
        from pkg import a
    ```

    **Case 3**
    ```python title="src/pkg/m/a.py"
    from . import b
    ```

    ```python title="src/pkg/m/b.py"
    from ..m.a import A
    ```

    **Case 4**
    ```python title="src/pkg/a.py"
    import pkg.a
    ```


### `natures.one-composition-root`

only the composition root names a concretion: a driver or an adapter is imported by the lifespan, an entrypoint or the dependency chain, and everything else is handed it through its port

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `graph` |
| Fix | none — the module takes the port instead of the class, and the root that passes the concretion in is the author's to wire |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/lifespan/providers.py"
    from pkg.providers.drivers.db.psqlpy import PsqlpyDriver
    ```

    ```python title="src/pkg/providers/drivers/db/psqlpy.py"
    class PsqlpyDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/store.py"
    from pkg.ports.database import DatabasePort
    ```

    ```python title="src/pkg/ports/database.py"
    class DatabasePort: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/db/base.py"
    class Base: ...
    ```

    ```python title="src/pkg/providers/drivers/db/psqlpy.py"
    from pkg.providers.drivers.db import base
    ```

    **Case 4**
    ```python title="src/pkg/engines/store.py"
    from typing import TYPE_CHECKING

    if TYPE_CHECKING:
        from pkg.providers.drivers.db.psqlpy import PsqlpyDriver
    ```

    ```python title="src/pkg/providers/drivers/db/psqlpy.py"
    class PsqlpyDriver: ...
    ```

    **Case 5**
    ```python title="src/pkg/api/admin.py"
    from pkg.providers.drivers.db.psqlpy import PsqlpyDriver
    ```

    ```python title="src/pkg/cli/commands/keys.py"
    import pkg.providers.drivers.db.psqlpy
    ```

    ```python title="src/pkg/providers/drivers/db/psqlpy.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/systems/tagui/door.py"
    from pkg.providers.drivers.db.psqlpy import PsqlpyDriver
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/store.py"
    from pkg.providers.drivers.db.psqlpy import PsqlpyDriver
    ```

    ```python title="src/pkg/providers/drivers/db/psqlpy.py"
    class PsqlpyDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/keys.py"
    import pkg.providers.adapters.crypto.argon
    ```

    ```python title="src/pkg/providers/adapters/crypto/argon.py"
    class ArgonAdapter: ...
    ```


### `natures.processor-alone`

a layer of entities has no family folder: a folder of `processors/` is one processor's package — lift each independent processor to the layer's root (`processors/<name>.py`, or its package), and one a sibling alone builds or receives becomes that sibling's node (`nodes/<name>.py`, class `<Name>Node`)

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which class is the entity and which the node is the author's design |

=== "Passes"

    ```python title="src/pkg/processors/command/nodes/search.py"
    class SearchNode: ...
    ```

    ```python title="src/pkg/processors/command/processor.py"
    class CommandProcessor: ...
    ```

=== "Breaks"

    ```python title="src/pkg/processors/command/call.py"
    class CommandProcessor: ...
    ```

    ```python title="src/pkg/processors/command/search.py"
    class SearchProcessor: ...
    ```


### `natures.processor-async`

a processor's `run` is `async def`: the caller awaits every piece of the house, and a sync `run` on the loop blocks it for as long as it works; make `run` async, or it is no processor: a pure, atomic, CPU-bound function belongs in `ops/<category>.py`, named `<category>_<scope>`; making `run` async reaches every door that calls it: a sync CLI command that calls `asyncio.run` fails inside a test's running loop, so it becomes async too, and its blocking file I/O then moves to a thread (ruff ASYNC240)

| | |
|---|---|
| Law | 14 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — turning a method into a coroutine changes every caller, and a function that is no processor moves to ops/ under the name its category gives it, which only its author knows |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/doc.py"
    class DocProcessor:
        async def run(self, raw: bytes) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/doc.py"
    class DocProcessor:
        async def process(self, raw: bytes) -> str: ...
    ```

=== "Breaks"

    ```python title="src/pkg/processors/mask.py"
    class MaskProcessor:
        def run(self, data: str) -> str: ...
    ```


### `natures.processor-folder`

a first-level folder of `processors/` is an entity's package: it holds `processor.py`, never a group of processors — lift each to the layer's root

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module holds the entity, and where the others go, is the author's design |

=== "Passes"

    ```python title="src/pkg/processors/ocr/models.py"
    class OCRMedia: ...
    ```

    ```python title="src/pkg/processors/ocr/processor.py"
    class OCRProcessor: ...
    ```

=== "Breaks"

    ```python title="src/pkg/processors/agents/ocr.py"
    class OCRProcessor: ...
    ```

    ```python title="src/pkg/processors/agents/summary.py"
    class SummaryProcessor: ...
    ```


### `natures.provider-layout`

a provider lives at providers/<drivers|adapters>/<capability>/<name>.py: the folder is the capability, the file the implementation

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — the capability is the module of the port the provider meets, and which port that is, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/drivers/database/psqlpy.py"
    class PsqlpyDriver: ...
    ```

=== "Breaks"

    ```python title="src/pkg/providers/drivers/psqlpy.py"
    class PsqlpyDriver: ...
    ```


### `natures.provider-port`

a provider descends from the capability port it meets: a driver of `providers/drivers/<category>/` or an adapter of `providers/adapters/<category>/` subclasses a port of `ports/providers/<category>.py` (or of `ports/providers/<category>/`) — the lifecycle base alone (`LifecycleProviderPort`) says how it lives, never what it offers: `FilesIpidDriver(IpidPort)`

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which capability port the provider meets is the author's to name |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ports/providers/base.py"
    from typing import Protocol


    class LifecycleProviderPort(Protocol): ...
    ```

    ```python title="src/pkg/ports/providers/document.py"
    from pkg.ports.providers.base import LifecycleProviderPort


    class IpidPort(LifecycleProviderPort): ...
    ```

    ```python title="src/pkg/providers/drivers/document/ipid/driver.py"
    from pkg.ports.providers.document import IpidPort


    class FilesIpidDriver(IpidPort): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/providers/base.py"
    from typing import Protocol


    class LifecycleProviderPort(Protocol): ...
    ```

    ```python title="src/pkg/providers/drivers/http/client.py"
    from pkg.ports.providers.base import LifecycleProviderPort


    class HTTPDriver(LifecycleProviderPort): ...
    ```

=== "Breaks"

    ```python title="src/pkg/ports/providers/base.py"
    from typing import Protocol


    class LifecycleProviderPort(Protocol): ...
    ```

    ```python title="src/pkg/ports/providers/document.py"
    from pkg.ports.providers.base import LifecycleProviderPort


    class IpidPort(LifecycleProviderPort): ...
    ```

    ```python title="src/pkg/providers/drivers/document/ipid/driver.py"
    from pkg.ports.providers.base import LifecycleProviderPort


    class FilesIpidDriver(LifecycleProviderPort): ...
    ```


### `natures.provider-present`

a provider's module, providers/<nature>/<capability>/<name>.py, holds its provider: a class ending in its nature

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — a module with no provider is moved or merged, and only its author knows where it belongs |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class SerperWebDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd.py"
    class Hint: ...


    class AnytomdAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/web/models.py"
    class Hit: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/http/auth.py"
    class KeyAuth: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/drivers/model/embed/fast.py"
    class FastEmbedDriver: ...
    ```

    **Case 6**
    ```python title="src/pkg/providers/drivers/insurer/azs/bank.py"
    class Rates: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/http/sign.py"
    class KeyAuth: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd.py"
    class AnytomdDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/model/embed/fast.py"
    class Pool: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/insurer/azs/quote.py"
    class Quote: ...
    ```


### `natures.provider-spec`

a provider that holds state declares its ProviderSpec: `spec` bound in its class body, its own or inherited; a stateless in-process adapter declares none

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — where the work happens, what it consumes and how it runs are the provider's to declare |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class SerperWebDriver:
        spec: ClassVar[ProviderSpec] = ProviderSpec(name="serper")
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class HTTPDriver:
        spec = ProviderSpec(name="http")


    class SerperWebDriver(HTTPDriver): ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class HTTPDriver:
        spec = ProviderSpec(name="http")


    class JSONDriver(HTTPDriver): ...


    class SerperWebDriver(JSONDriver): ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/chat/tiered.py"
    import abc


    class TieredChatDriver(abc.ABC):
        spec: ClassVar[ProviderSpec]

        @abc.abstractmethod
        async def run(self, prompt: str) -> str: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/drivers/chat/tiered.py"
    from abc import ABC, abstractmethod


    class TieredChatDriver(ABC):
        spec: ClassVar[ProviderSpec]

        @abstractmethod
        async def run(self, prompt: str) -> str: ...


    class OllamaChatDriver(TieredChatDriver):
        spec = ProviderSpec(name="ollama")

        async def run(self, prompt: str) -> str: ...
    ```

    **Case 6**
    ```python title="src/pkg/providers/drivers/web/http.py"
    from abc import ABC


    class HTTPDriver(ABC):
        spec: ClassVar[ProviderSpec]
    ```

    **Case 7**
    ```python title="src/pkg/providers/adapters/codec/toml.py"
    from typing import ClassVar


    class TomlCodecAdapter:
        format: ClassVar[str] = "toml"

        def loads(self, data: bytes) -> dict[str, str]: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/store/postgres.py"
    class PostgresStoreDriver:
        async def __aenter__(self): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class SerperWebDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/markdown/anytomd.py"
    class AnytomdAdapter:
        spec: ClassVar[ProviderSpec]

        def __init__(self, model: str) -> None:
            self._model = model
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/chat/tiered.py"
    from abc import ABC, abstractmethod


    class TieredChatDriver(ABC):
        spec: ClassVar[ProviderSpec]

        @abstractmethod
        async def run(self, prompt: str) -> str: ...


    class OllamaChatDriver(TieredChatDriver):
        async def run(self, prompt: str) -> str: ...
    ```


### `natures.provider-surname`

every class of a provider's module ends in its nature, Driver under drivers/, Adapter under adapters/: a class beside an entity carries its surname, or lives in models.py

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `warning` |
| Engine | `profile` |
| Fix | none — a rename rewrites every importer, and a class that is no provider belongs in another module |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/database/psqlpy.py"
    class PsqlpyDriver: ...


    class PooledPsqlpyDriver(PsqlpyDriver): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/database/models.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/insurer/azs/wires.py"
    class SoapWire: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/database/psqlpy.py"
    class PsqlpyDriver: ...


    class Row: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/embed/fast.py"
    class FastEmbedDriver: ...


    class Pool: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/markdown/anytomd.py"
    class AnytomdDriver: ...
    ```


### `natures.providers-root`

`providers/` holds its two natures: `drivers/` (the work happens outside the process) and `adapters/` (a library runs inside it); a loose module or any other folder is no provider — it belongs to a nature, or to another layer

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which nature a stray module belongs to, and whether it is a driver or an adapter at all, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/adapters/model/embed.py"
    class EmbedAdapter: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database.py"
    class DatabaseDriver: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/loose.py"
    class Loose: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/other/store.py"
    class Store: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/models.py"
    class Row: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/state.py"
    class ProvidersState: ...
    ```


### `natures.public-interface`

a module imports another only through what that module's interface exposes

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — the name either joins the interface or the import goes through one it already exposes |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg.b import y
    ```

    ```python title="src/pkg/b.py"
    y = 1
    z = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [[interfaces]]
    expose = ["y"]
    from = ["pkg.b"]
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg.b import z
    ```

    ```python title="src/pkg/b.py"
    y = 1
    z = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [[interfaces]]
    expose = ["y"]
    from = ["pkg.b"]
    ```


### `natures.src-layer`

the first level of `src/<pkg>/` is the house's layers — providers, engines, processors, ports, models, state, infra, ops, logic — the doors of its software category — api, cli, worker (a queue consumer), mcp (an MCP server) — and `main.py`, the root; anything else is a layer nobody declared: add it in `[tool.law.profiles.layer] categories` only by a recorded decision (tach holds every layer that imports; this catches the one that imports nothing)

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layer a stray module belongs to is read from what it does |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/run.py"
    x = 1
    ```

    ```python title="src/pkg/ui/index.ts"
    export {};
    ```

    **Case 2**
    ```python title="src/pkg/__main__.py"
    from pkg.main import main
    ```

    ```python title="src/pkg/main.py"
    def main() -> None: ...
    ```

    ```python title="src/pkg/mcp/app.py"
    def build() -> None: ...
    ```

    ```python title="src/pkg/providers/drivers/store/redis.py"
    class RedisDriver: ...
    ```

    ```python title="src/pkg/worker/app.py"
    def build() -> None: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/helpers/text.py"
    def text_fold() -> None: ...
    ```

    **Case 2**
    ```python title="src/pkg/utils.py"
    def run() -> None: ...
    ```


### `natures.state-pure`

a layer's state branch lives in `state/<layer>.py`, never in `<layer>/state.py` (`infra/state.py` is the node `State`, the one exception) and never in `models/`: `models/` is the floor every layer reads and a branch names concretions, the top of the graph; `state/` stands at the composition root, one module per branch and `state/process.py` the root

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the branch moves to state/<layer>.py and every importer follows; whether it splits first is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/app.py"
    from pkg.state.api import ApiState
    ```

    ```python title="src/pkg/state/api.py"
    class ApiState: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/ports/state.py"
    from typing import Protocol


    class StatePort(Protocol): ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/state/channels.py"
    class Channel: ...
    ```

    **Case 4**
    ```python title="src/pkg/infra/state.py"
    class State: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/state.py"
    class AppState: ...
    ```

    **Case 2**
    ```python title="src/pkg/api/lifespan.py"
    from pkg.logic.state import LogicState
    ```

    ```python title="src/pkg/logic/state.py"
    class LogicState: ...
    ```

    **Case 3**
    ```python title="src/pkg/api/app.py"
    from pkg.engines.state import EnginesState
    ```

    ```python title="src/pkg/engines/state.py"
    class EnginesState: ...
    ```

    **Case 4**
    ```python title="src/pkg/models/logic/state.py"
    class LogicState: ...
    ```

    **Case 5**
    ```python title="src/pkg/models/state.py"
    class State: ...
    ```


### `natures.used-ignore`

a tach-ignore ignores an import tach would otherwise refuse

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | `safe` |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg import b  # tach-ignore(legacy) pkg.b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    import os  # tach-ignore(legacy) pkg.b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/a.py"
    import os  # tach-ignore(legacy) pkg.b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

    **Case 2**
    ```python title="src/pkg/a.py"
    import os
        # tach-ignore(legacy) pkg.b
    x = 1
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

    **Case 3**
    ```python title="src/pkg/a.py"
    import os  # tach-ignore(legacy) pkg.b
    # tach-ignore(own line) pkg.b
    x = 1
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/a.py"
    import os
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

    **Case 2**
    ```python title="src/pkg/a.py"
    import os
    x = 1
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```

    **Case 3**
    ```python title="src/pkg/a.py"
    import os
    x = 1
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = []

    [[modules]]
    path = "pkg.b"
    depends_on = []

    [rules]
    unused_ignore_directives = "error"
    require_ignore_directive_reasons = "error"
    ```


### `natures.visible-dependency`

a module depends only on modules whose visibility admits it

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `tach` |
| Fix | none — widening a module's visibility or dropping the dependency is a decision on the boundary |

=== "Passes"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="src/pkg/c.py"
    z = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    visibility = ["pkg.a"]

    [[modules]]
    path = "pkg.c"
    depends_on = []
    ```

=== "Breaks"

    ```python title="src/pkg/a.py"
    from pkg import b
    ```

    ```python title="src/pkg/b.py"
    y = 1
    ```

    ```python title="src/pkg/c.py"
    z = 1
    ```

    ```python title="tach.toml"
    source_roots = ["src"]

    [[modules]]
    path = "pkg.a"
    depends_on = ["pkg.b"]

    [[modules]]
    path = "pkg.b"
    depends_on = []
    visibility = ["pkg.c"]

    [[modules]]
    path = "pkg.c"
    depends_on = []
    ```

