# OST

The `eager` rules whose own set is OST.

### `natures.adapter-companion`

a companion holds no Adapter: the entity lives in `adapter.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `adapter.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/base.py"
    class BaseAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class Row: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/wires.py"
    class AskWire: ...


    class AskAdapter: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/nodes/read.py"
    class ReadAdapter: ...
    ```


### `natures.adapter-depth`

adapters are cut at most two category folders deep, `adapters/<category>/<capability>/`, and then comes the entity: a brand's file, or its package, which is the last level; a folder three levels down is one entity's package, holding `adapter.py` and its companions, never a third level of brands; a companion's folder (`wires/`, `nodes/`, `models/`) is no level

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which of the folders is the category, which the capability and which the brand, and where the modules beside the entity go, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/adapters/service/command/ground/adapter.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/wires.py"
    class FeedbackWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/psqlpy/adapter.py"
    class PsqlpyAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/psqlpy/models/row.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/insurer/azd/quote.py"
    class AZDQuoteAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/insurer/azd/wires/car.py"
    class LeadAskWire: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/insurer/azs/issue/adapter.py"
    class AZSIssueAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/insurer/azs/issue/car.py"
    class AZSCarIssueAdapter: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/insurer/azs/issue/car.py"
    class AZSCarIssueAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/insurer/azs/issue/adapter.py"
    class AZSIssueAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/insurer/azs/issue/car/adapter.py"
    class AZSCarIssueAdapter: ...
    ```


### `natures.adapter-flat`

a companion of a Adapter package is one level: `models/`, `nodes/`, `wires/` and the rest hold modules only, never a folder — fold a deeper tree into the companion's modules, or lift what is an entity of its own out of the package

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module the deeper files fold into, or whether they are an entity of their own, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/adapters/store/database/psycopg/adapter.py"
    class ScanAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/models/row.py"
    class Row: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/nodes/read.py"
    class ReadNode: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/store/database/psycopg/adapter.py"
    class ScanAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/models/deep/row.py"
    class Row: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/store/database/psycopg/adapter.py"
    class ScanAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/nodes/deep/read.py"
    class ReadNode: ...
    ```


### `natures.adapter-module`

name the module that holds an entity `adapter.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Adapter classes is a family and is not judged, and neither is a brand's file in a category or capability folder (`ground.py` holding `GroundCommandAdapter`), which asks no `adapter.py` unless the brand is a package already

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class AnytomdResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/call.py"
    class CallAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/search.py"
    class SearchAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/graph.py"
    class AnytomdAdapter: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/adapters/service/command/ground/adapter.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/models.py"
    class FeedbackWire: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/graph.py"
    class AnytomdAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class AnytomdResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/anytomd.py"
    class AnytomdAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/service/command/ground/graph.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/models.py"
    class FeedbackWire: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.providers.adapters.markdown.anytomd.graph import AnytomdAdapter
    import pkg.providers.adapters.markdown.anytomd.graph
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/graph.py"
    class AnytomdAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class AnytomdResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.providers.adapters.markdown.anytomd.adapter import AnytomdAdapter
    import pkg.providers.adapters.markdown.anytomd.adapter
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class AnytomdResult: ...
    ```


### `natures.adapter-package`

a adapter package holds `adapter.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Adapter (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.adapter] companions = [...]`, `[profiles.adapter]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/__init__.py"

    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/call.py"
    class CallAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/search.py"
    class SearchAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/wires.py"
    class FeedbackWire: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/queries.py"
    Q = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/helpers.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/markdown/anytomd/adapter.py"
    class AnytomdMarkdownAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/markdown/anytomd/enums.py"
    class Mode: ...
    ```


### `natures.adapter-sibling`

a provider is cut by category of service and the brand is its entity: a declared companion beside brand files in a category or capability folder is the family's when two or more brands read it, directly or through another companion (the family's `base.py`); read by one brand it is that brand's, which becomes a package (`<brand>/adapter.py` beside it); read by none it is nobody's; the unsafe fix makes the one brand that reads it a package and rewrites every importer; a module that is no companion is natures.adapter-package's

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/service/command/ground/adapter.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/wires.py"
    class FeedbackWire: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/store/psqlpy/adapter.py"
    class PsqlpyAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/psqlpy/models.py"
    class Row: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/adapters/service/command/client.py"
    class HTTPAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/adapters/service/web/searxng.py"
    from pkg.providers.adapters.service.web.wires import Query


    class SearxngWebAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/web/serper.py"
    from pkg.providers.adapters.service.web.wires import Query


    class SerperWebAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/web/wires.py"
    class Query: ...
    ```

    **Case 6**
    ```python title="src/pkg/providers/adapters/service/command/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/store/ports.py"
    class RedisFile: ...
    ```

    ```python title="src/pkg/providers/adapters/store/redis.py"
    class RedisAdapter: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/service/web/searxng.py"
    from pkg.providers.adapters.service.web.wires import Query


    class SearxngWebAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/web/serper.py"
    class SerperWebAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/web/wires.py"
    class Query: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.providers.adapters.service.command.ground import GroundCommandAdapter
    from pkg.providers.adapters.service.command.models import FeedbackWire
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground.py"
    from pkg.providers.adapters.service.command.models import FeedbackWire


    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/models.py"
    class FeedbackWire: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.providers.adapters.service.command.ground.adapter import GroundCommandAdapter
    from pkg.providers.adapters.service.command.ground.models import FeedbackWire
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/adapter.py"
    from pkg.providers.adapters.service.command.ground.models import FeedbackWire


    class GroundCommandAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/service/command/ground/models.py"
    class FeedbackWire: ...
    ```


### `natures.adapter-single`

a module that holds a Adapter holds that one class: each other class goes to the companion it is — the handle the adapter hands out open (a signed client, a transaction, a session) to `handle.py`, a corrected third-party class to `vendor.py`, a wire to `wires.py`, a model or an enum to `models.py`, a family's abstract base to `base.py`, another Adapter to a brand module of its own; the finding names the companion the class reads as

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the split routes every companion to `models.py` only, and which companion a class is (the handle above all: a class the adapter calls or holds) is read off its shape, never proven: the move is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/adapters/store/database/psycopg/adapter.py"
    class PsycopgDatabaseAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/handle.py"
    class PsycopgTransaction: ...
    ```

    ```python title="src/pkg/providers/adapters/store/database/psycopg/models.py"
    class Row: ...


    class Page: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/service/web/serper.py"
    class SerperWebAdapter: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/store/database/psycopg.py"
    class PsycopgTransaction: ...


    class PsycopgDatabaseAdapter:
        def open(self):
            return PsycopgTransaction()
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/http/adapter.py"
    from pkg.base import Holding


    class SignedHTTP: ...


    class HTTPAdapter(Holding[SignedHTTP]): ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/adapters/insurer/azs/issue.py"
    class AZSIssueAdapter: ...


    class AZSCarIssueAdapter(AZSIssueAdapter): ...


    class AZSMotoIssueAdapter(AZSIssueAdapter): ...
    ```


### `natures.adapter-vendor`

a third-party class corrected by inheritance is vendored: it lives in `vendor.py` beside the adapters that use it, never in a module of its own nor in the adapter's; the Adapter itself may inherit a library's class, and the declarations of `models` and `wires` may inherit a library's data base; a base that does not resolve through the venv proves nothing

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — a vendored class moves to `vendor.py` with the imports it uses; which ones, and whether it is a correction at all, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/__init__.py"
    from langchain_google_genai.chat_models import ChatGoogleGenerativeAI
    ```

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/chat_models.py"
    class ChatGoogleGenerativeAI: ...
    ```

    ```python title=".venv/lib/python3.14/site-packages/msgspec/__init__.py"
    class Struct: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/gemini.py"
    class GeminiChatAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/vendor.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/vertex.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class VertexChatAdapter(ChatGoogleGenerativeAI): ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/wires.py"
    import msgspec


    class AskWire(msgspec.Struct): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/model/chat/gemini.py"
    class GeminiChatAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/google.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```

=== "Breaks"

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/__init__.py"
    from langchain_google_genai.chat_models import ChatGoogleGenerativeAI
    ```

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/chat_models.py"
    class ChatGoogleGenerativeAI: ...
    ```

    ```python title=".venv/lib/python3.14/site-packages/msgspec/__init__.py"
    class Struct: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/gemini.py"
    class GeminiChatAdapter: ...
    ```

    ```python title="src/pkg/providers/adapters/model/chat/google.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```


### `natures.driver-companion`

a companion holds no Driver: the entity lives in `driver.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `driver.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/store/auth/postgres/driver.py"
    class PostgresAuthDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/auth/postgres/handle.py"
    class PostgresTransaction: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/base.py"
    class BaseDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/models.py"
    class Row: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/wires.py"
    class AskWire: ...


    class AskDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/nodes/read.py"
    class ReadDriver: ...
    ```


### `natures.driver-depth`

drivers are cut at most two category folders deep, `drivers/<category>/<capability>/`, and then comes the entity: a brand's file, or its package, which is the last level; a folder three levels down is one entity's package, holding `driver.py` and its companions, never a third level of brands; a companion's folder (`wires/`, `nodes/`, `models/`) is no level

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which of the folders is the category, which the capability and which the brand, and where the modules beside the entity go, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/service/command/ground/driver.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/wires.py"
    class FeedbackWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/psqlpy/driver.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/psqlpy/models/row.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/insurer/azd/quote.py"
    class AZDQuoteDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/insurer/azd/wires/car.py"
    class LeadAskWire: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/insurer/azs/issue/car.py"
    class AZSCarIssueDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/insurer/azs/issue/driver.py"
    class AZSIssueDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/insurer/azs/issue/car.py"
    class AZSCarIssueDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/insurer/azs/issue/car/driver.py"
    class AZSCarIssueDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/insurer/azs/issue/driver.py"
    class AZSIssueDriver: ...
    ```


### `natures.driver-flat`

a companion of a Driver package is one level: `models/`, `nodes/`, `wires/` and the rest hold modules only, never a folder — fold a deeper tree into the companion's modules, or lift what is an entity of its own out of the package

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module the deeper files fold into, or whether they are an entity of their own, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/drivers/store/database/psycopg/driver.py"
    class ScanDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/models/row.py"
    class Row: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/nodes/read.py"
    class ReadNode: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/store/database/psycopg/driver.py"
    class ScanDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/models/deep/row.py"
    class Row: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/store/database/psycopg/driver.py"
    class ScanDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/nodes/deep/read.py"
    class ReadNode: ...
    ```


### `natures.driver-module`

name the module that holds an entity `driver.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Driver classes is a family and is not judged, and neither is a brand's file in a category or capability folder (`ground.py` holding `GroundCommandDriver`), which asks no `driver.py` unless the brand is a package already

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/database/psqlpy/driver.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/models.py"
    class PsqlpyResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/database/psqlpy/call.py"
    class CallDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/search.py"
    class SearchDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/database/psqlpy/graph.py"
    class PsqlpyDriver: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/drivers/service/command/ground/driver.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/models.py"
    class FeedbackWire: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/database/psqlpy/graph.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/models.py"
    class PsqlpyResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/database/psqlpy/psqlpy.py"
    class PsqlpyDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/service/command/ground/graph.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/models.py"
    class FeedbackWire: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.providers.drivers.database.psqlpy.graph import PsqlpyDriver
    import pkg.providers.drivers.database.psqlpy.graph
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/graph.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/models.py"
    class PsqlpyResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.providers.drivers.database.psqlpy.driver import PsqlpyDriver
    import pkg.providers.drivers.database.psqlpy.driver
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/driver.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/database/psqlpy/models.py"
    class PsqlpyResult: ...
    ```


### `natures.driver-package`

a driver package holds `driver.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Driver (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.driver] companions = [...]`, `[profiles.driver]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/__init__.py"

    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/call.py"
    class CallDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/search.py"
    class SearchDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/wires.py"
    class FeedbackWire: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/queries.py"
    Q = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/helpers.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class GeminiDecideDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/decide/gemini/enums.py"
    class Mode: ...
    ```


### `natures.driver-sibling`

a provider is cut by category of service and the brand is its entity: a declared companion beside brand files in a category or capability folder is the family's when two or more brands read it, directly or through another companion (the family's `base.py`); read by one brand it is that brand's, which becomes a package (`<brand>/driver.py` beside it); read by none it is nobody's; the unsafe fix makes the one brand that reads it a package and rewrites every importer; a module that is no companion is natures.driver-package's

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/service/command/ground/driver.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/wires.py"
    class FeedbackWire: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/store/psqlpy/driver.py"
    class PsqlpyDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/psqlpy/models.py"
    class Row: ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/drivers/service/command/client.py"
    class HTTPDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 5**
    ```python title="src/pkg/providers/drivers/service/web/searxng.py"
    from pkg.providers.drivers.service.web.wires import Query


    class SearxngWebDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/web/serper.py"
    from pkg.providers.drivers.service.web.wires import Query


    class SerperWebDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/web/wires.py"
    class Query: ...
    ```

    **Case 6**
    ```python title="src/pkg/providers/drivers/service/command/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/models.py"
    class FeedbackWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/store/ports.py"
    class RedisFile: ...
    ```

    ```python title="src/pkg/providers/drivers/store/redis.py"
    class RedisDriver: ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/service/web/searxng.py"
    from pkg.providers.drivers.service.web.wires import Query


    class SearxngWebDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/web/serper.py"
    class SerperWebDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/web/wires.py"
    class Query: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.providers.drivers.service.command.ground import GroundCommandDriver
    from pkg.providers.drivers.service.command.models import FeedbackWire
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground.py"
    from pkg.providers.drivers.service.command.models import FeedbackWire


    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/models.py"
    class FeedbackWire: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.providers.drivers.service.command.ground.driver import GroundCommandDriver
    from pkg.providers.drivers.service.command.ground.models import FeedbackWire
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/driver.py"
    from pkg.providers.drivers.service.command.ground.models import FeedbackWire


    class GroundCommandDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/service/command/ground/models.py"
    class FeedbackWire: ...
    ```


### `natures.driver-single`

a module that holds a Driver holds that one class: each other class goes to the companion it is — the handle the driver hands out open (a signed client, a transaction, a session) to `handle.py`, a corrected third-party class to `vendor.py`, a wire to `wires.py`, a model or an enum to `models.py`, a family's abstract base to `base.py`, another Driver to a brand module of its own; the finding names the companion the class reads as

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the split routes every companion to `models.py` only, and which companion a class is (the handle above all: a class the driver calls or holds) is read off its shape, never proven: the move is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/store/database/psycopg/driver.py"
    class PsycopgDatabaseDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/handle.py"
    class PsycopgTransaction: ...
    ```

    ```python title="src/pkg/providers/drivers/store/database/psycopg/models.py"
    class Row: ...


    class Page: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/service/web/serper.py"
    class SerperWebDriver: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/store/database/psycopg.py"
    class PsycopgTransaction: ...


    class PsycopgDatabaseDriver:
        def open(self):
            return PsycopgTransaction()
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/http/driver.py"
    from pkg.base import Holding


    class SignedHTTP: ...


    class HTTPDriver(Holding[SignedHTTP]): ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/insurer/azs/issue.py"
    class AZSIssueDriver: ...


    class AZSCarIssueDriver(AZSIssueDriver): ...


    class AZSMotoIssueDriver(AZSIssueDriver): ...
    ```


### `natures.driver-vendor`

a third-party class corrected by inheritance is vendored: it lives in `vendor.py` beside the drivers that use it, never in a module of its own nor in the driver's; the Driver itself may inherit a library's class, and the declarations of `models` and `wires` may inherit a library's data base; a base that does not resolve through the venv proves nothing

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — a vendored class moves to `vendor.py` with the imports it uses; which ones, and whether it is a correction at all, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/__init__.py"
    from langchain_google_genai.chat_models import ChatGoogleGenerativeAI
    ```

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/chat_models.py"
    class ChatGoogleGenerativeAI: ...
    ```

    ```python title=".venv/lib/python3.14/site-packages/msgspec/__init__.py"
    class Struct: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/gemini.py"
    class GeminiChatDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/vendor.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/vertex.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class VertexChatDriver(ChatGoogleGenerativeAI): ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/wires.py"
    import msgspec


    class AskWire(msgspec.Struct): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/chat/gemini.py"
    class GeminiChatDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/google.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```

=== "Breaks"

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/__init__.py"
    from langchain_google_genai.chat_models import ChatGoogleGenerativeAI
    ```

    ```python title=".venv/lib/python3.14/site-packages/langchain_google_genai/chat_models.py"
    class ChatGoogleGenerativeAI: ...
    ```

    ```python title=".venv/lib/python3.14/site-packages/msgspec/__init__.py"
    class Struct: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/gemini.py"
    class GeminiChatDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/model/chat/google.py"
    from langchain_google_genai import ChatGoogleGenerativeAI


    class GoogleChat(ChatGoogleGenerativeAI):
        def invoke(self) -> None: ...
    ```


### `natures.engine-companion`

a companion holds no Engine: the entity lives in `engine.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `engine.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/engines/cache/base.py"
    class BaseEngine: ...
    ```

    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class Row: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/wires.py"
    class AskWire: ...


    class AskEngine: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/nodes/read.py"
    class ReadEngine: ...
    ```


### `natures.engine-flat`

a companion of a Engine package is one level: `models/`, `nodes/`, `wires/` and the rest hold modules only, never a folder — fold a deeper tree into the companion's modules, or lift what is an entity of its own out of the package

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module the deeper files fold into, or whether they are an entity of their own, is the author's to say |

=== "Passes"

    ```python title="src/pkg/engines/lock/engine.py"
    class ScanEngine: ...
    ```

    ```python title="src/pkg/engines/lock/models/row.py"
    class Row: ...
    ```

    ```python title="src/pkg/engines/lock/nodes/read.py"
    class ReadNode: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/lock/engine.py"
    class ScanEngine: ...
    ```

    ```python title="src/pkg/engines/lock/models/deep/row.py"
    class Row: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/lock/engine.py"
    class ScanEngine: ...
    ```

    ```python title="src/pkg/engines/lock/nodes/deep/read.py"
    class ReadNode: ...
    ```


### `natures.engine-module`

name the module that holds an entity `engine.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Engine classes is a family and is not judged

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class CacheResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/call.py"
    class CallEngine: ...
    ```

    ```python title="src/pkg/engines/cache/search.py"
    class SearchEngine: ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/cache/graph.py"
    class CacheEngine: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache/graph.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class CacheResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/cache.py"
    class CacheEngine: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.engines.cache.graph import CacheEngine
    import pkg.engines.cache.graph
    ```

    ```python title="src/pkg/engines/cache/graph.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class CacheResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.engines.cache.engine import CacheEngine
    import pkg.engines.cache.engine
    ```

    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class CacheResult: ...
    ```


### `natures.engine-package`

a engine package holds `engine.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Engine (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.engine] companions = [...]`, `[profiles.engine]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache/__init__.py"

    ```

    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/engines/cache/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/engines/cache/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/engines/cache/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/call.py"
    class CallEngine: ...
    ```

    ```python title="src/pkg/engines/cache/search.py"
    class SearchEngine: ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/queries.py"
    Q = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/helpers.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/engine.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/cache/enums.py"
    class Mode: ...
    ```


### `natures.engine-single`

a module that holds a Engine holds that one class: each other class goes to the companion it is — the handle the engine hands out open to `handle.py`, a corrected third-party class to `vendor.py`, a wire to `wires.py`, a model or an enum to `models.py`, a family's abstract base to `base.py`, another Engine to a module of its own; the finding names the companion the class reads as

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the split routes every companion to `models.py` only, and which companion a class is (the handle above all) is read off its shape, never proven: the move is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/scan/engine.py"
    class ScanEngine: ...
    ```

    ```python title="src/pkg/engines/scan/models.py"
    class Row: ...


    class Page: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    class CatalogEngine: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/catalog.py"
    class CatalogEngine: ...


    class OtherEngine: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/catalog.py"
    class Row: ...


    class CatalogEngine: ...
    ```

    **Case 3**
    ```python title="src/pkg/engines/scan/engine.py"
    class Page: ...


    class ScanEngine: ...
    ```


### `natures.entity-companion`

a category folder of entities (`logic/<category>/`, `api/<category>/`) holds its entities and the closed list of companions (`[tool.law.profiles.logic] companions`: models, ports, wires, auth, bank, vendor, base, handle, nodes, and those a project declares): any other module or folder that holds no entity is a drawer, a name for what belongs to an entity or to the layers `models/` and `ports/`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which entity the module belongs to, or which companion it is, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/cards/accept.py"
    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/bank.py"
    class Words: ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/cards/accept/card.py"
    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/accept/models.py"
    class Piece: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/cards/accept.py"
    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/helpers.py"
    class Piece: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/cards/accept.py"
    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/pieces/amount.py"
    class Amount: ...
    ```


### `natures.entity-sibling`

a companion beside several entities is the family's or one entity's: in a folder of entities (`logic/agents/`, `logic/tools/` — a module or a folder holding a class that bears the surname of a folder above it), a declared companion that no entity reads is nobody's and goes; one that a single entity reads is that entity's and lives in its package (`<entity>/models.py`); one that several read is the family's, which is its `base.py` (or the folder's `ports.py`): a loose `models.py` or `bank.py` shared by siblings has its content moved there

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which entity owns the companion, and what of it joins the family's base.py, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.base import Card


    class AcceptCard(Card): ...
    ```

    ```python title="src/pkg/logic/cards/base.py"
    class Card: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    from pkg.logic.cards.base import Card


    class OfferCard(Card): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/cards/accept/card.py"
    from pkg.logic.cards.accept.models import Piece


    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/accept/models.py"
    class Piece: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    class OfferCard: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.ports import CardPort


    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    from pkg.logic.cards.ports import CardPort


    class OfferCard: ...
    ```

    ```python title="src/pkg/logic/cards/ports.py"
    from typing import Protocol


    class CardPort(Protocol): ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.models import Piece


    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.models import Piece


    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    class OfferCard: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.models import Piece


    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    class Piece: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    from pkg.logic.cards.models import Piece


    class OfferCard: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/cards/accept.py"
    class AcceptCard: ...
    ```

    ```python title="src/pkg/logic/cards/bank.py"
    class Words: ...
    ```

    ```python title="src/pkg/logic/cards/offer.py"
    class OfferCard: ...
    ```


### `natures.entity-stem`

a layer's root module holds the entity it is named for: `processors/catalog.py` holds `CatalogProcessor`, `engines/http.py` holds `HTTPEngine`; the module's name in CapWords (an acronym keeps its capitals), then the kind, and a second name is a second module

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — a rename rewrites every importer, and a class that is no entity of the module belongs in another module, which only its author knows |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/catalog.py"
    class CatalogProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/http.py"
    class HTTPEngine: ...


    class TieredHTTPEngine(HTTPEngine): ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 4**
    ```python title="src/pkg/engines/ocr/engine.py"
    class OCREngine: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/wrong/processor.py"
    class FooProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/key/engine.py"
    class LockEngine: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/catalog.py"
    class ReaderProcessor: ...
    ```

    **Case 4**
    ```python title="src/pkg/processors/catalog.py"
    class Reader(Processor): ...
    ```

    **Case 5**
    ```python title="src/pkg/engines/http.py"
    class Engine: ...
    ```


### `natures.layer-root`

a layer's root holds only its entities, `<layer>/<name>.py`, one `<Name><Kind>(<KindPort>)` each: models, enums and nodes sit elsewhere, what its entities share in `models/<layer>.py` (values only: the state branch is `state/<layer>.py`), what one entity names beside it in its package (`<layer>/<name>/models.py`), a pure function in `ops/`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which entity the file belongs to, or whether it is shared and goes to `models/<layer>.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/models/processors.py"
    class ScanResult: ...
    ```

    ```python title="src/pkg/processors/catalog.py"
    class CatalogProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

    ```python title="src/pkg/providers/drivers/database/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/state/processors.py"
    class ProcessorsState: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/models.py"
    class PIIKind: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/providers/adapters/nodes.py"
    class Node: ...
    ```


### `natures.middleware-alone`

a middleware package holds one middleware: under `logic/middlewares/<hook>/<name>/`, a second `*Middleware` — a package nested in it (`<name>/<sub>/middleware.py`) — is another middleware, and goes to the folder of its own hook as a package of its own; what both read is declared once and shared by name

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which hook the nested middleware belongs to is read from what it overrides: a move, not built |

=== "Passes"

    ```python title="src/pkg/logic/middlewares/before/ingest/middleware.py"
    class IngestMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...
    ```

    ```python title="src/pkg/logic/middlewares/before/ingest/models.py"
    class Read: ...
    ```

    ```python title="src/pkg/logic/middlewares/wrap/gate/middleware.py"
    class GateMiddleware(AgentMiddleware):
        async def awrap_model_call(self, request, handler): ...
    ```

=== "Breaks"

    ```python title="src/pkg/logic/middlewares/wrap/gate/middleware.py"
    class GateMiddleware(AgentMiddleware):
        async def awrap_model_call(self, request, handler): ...
    ```

    ```python title="src/pkg/logic/middlewares/wrap/gate/read/middleware.py"
    class ReadMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...
    ```


### `natures.middleware-companion`

a companion holds no Middleware: the entity lives in `middleware.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `middleware.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/logic/middlewares/ingest/base.py"
    class BaseMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class Row: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/wires.py"
    class AskWire: ...


    class AskMiddleware: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/nodes/read.py"
    class ReadMiddleware: ...
    ```


### `natures.middleware-hook`

middlewares are cut by when they apply, in LangChain v1's own words: `logic/middlewares/` holds only `before/` (before_agent, before_model), `wrap/` (wrap_model_call, wrap_tool_call) and `after/` (after_model, after_agent), and each middleware sits in the folder of its main hook — the one its `HOOK` names (a string, or a member of a `StrEnum` of hooks), which it must override, or else its first hook in that order; what it applies to (agent, model, tool) is the hook's to say, never a folder

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — a move to the hook's folder: not built yet |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/after/introspection/middleware.py"
    class IntrospectionMiddleware(AgentMiddleware):
        async def aafter_model(self, state): ...
    ```

    ```python title="src/pkg/logic/middlewares/before/heard.py"
    class HeardMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...
    ```

    ```python title="src/pkg/logic/middlewares/models.py"
    class Seen: ...
    ```

    ```python title="src/pkg/logic/middlewares/wrap/gate/middleware.py"
    class GateMiddleware(AgentMiddleware):
        async def awrap_model_call(self, request, handler): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/wrap/held.py"
    class HeldMiddleware(AgentMiddleware):
        async def awrap_tool_call(self, request, handler): ...

        async def aafter_agent(self, state): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/middlewares/after/introspection/middleware.py"
    class IntrospectionMiddleware(AgentMiddleware):
        HOOK: ClassVar[str] = 'after_model'

        async def abefore_agent(self, state): ...

        async def aafter_model(self, state): ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/middlewares/after/check.py"
    class CheckMiddleware(AgentMiddleware):
        HOOK: ClassVar[Hook] = Hook.AFTER_MODEL

        async def abefore_agent(self, state): ...

        async def aafter_model(self, state): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/after/introspection/middleware.py"
    class IntrospectionMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...

        async def aafter_model(self, state): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/after/probe.py"
    class ProbeMiddleware(AgentMiddleware):
        HOOK: ClassVar[str] = 'after_agent'

        async def aafter_model(self, state): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/middlewares/heard.py"
    class HeardMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/middlewares/introspection/middleware.py"
    class IntrospectionMiddleware(AgentMiddleware):
        async def aafter_model(self, state): ...
    ```

    **Case 5**
    ```python title="src/pkg/logic/middlewares/wrap/heard.py"
    class HeardMiddleware(AgentMiddleware):
        async def abefore_agent(self, state): ...

        async def awrap_model_call(self, request, handler): ...
    ```


### `natures.middleware-module`

name the module that holds an entity `middleware.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Middleware classes is a family and is not judged

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class IngestResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ingest/call.py"
    class CallMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/search.py"
    class SearchMiddleware: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/middlewares/ingest/graph.py"
    class IngestMiddleware: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/ingest/graph.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class IngestResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ingest/ingest.py"
    class IngestMiddleware: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.logic.middlewares.ingest.graph import IngestMiddleware
    import pkg.logic.middlewares.ingest.graph
    ```

    ```python title="src/pkg/logic/middlewares/ingest/graph.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class IngestResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.logic.middlewares.ingest.middleware import IngestMiddleware
    import pkg.logic.middlewares.ingest.middleware
    ```

    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class IngestResult: ...
    ```


### `natures.middleware-package`

a middleware package holds `middleware.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Middleware (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.middleware] companions = [...]`, `[profiles.middleware]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/ingest/__init__.py"

    ```

    ```python title="src/pkg/logic/middlewares/ingest/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ingest/call.py"
    class CallMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/search.py"
    class SearchMiddleware: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/queries.py"
    Q = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/middlewares/ingest/helpers.py"
    x = 1
    ```

    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ingest/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/logic/middlewares/ingest/middleware.py"
    class IngestMiddleware: ...
    ```


### `natures.models-enums`

enums are no companion of their own: fold `enums.py` into `models.py` under `##### ENUMS #####`, the models under `##### MODELS #####`; it becomes a `models/` folder only past the measure; the unsafe fix merges them and rewrites every importer, and is refused where it would make an import cycle or bind one name twice

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    ```python title="src/pkg/processors/scan/models.py"
    ##### ENUMS #####

    class Mode: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/scan/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/call.py"
    class CallTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/search.py"
    class SearchTool: ...
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/processors/scan/enums.py"
    from enum import StrEnum


    class Mode(StrEnum):
        A = "a"
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    from pkg.processors.scan.enums import Mode


    class ScanProcessor:
        mode: Mode
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/enums.py"
    from enum import StrEnum


    class Mode(StrEnum):
        A = "a"
    ```

    ```python title="src/pkg/processors/scan/models.py"
    """Scan models."""

    from dataclasses import dataclass

    from pkg.processors.scan.enums import Mode


    @dataclass
    class Result:
        mode: Mode
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    from pkg.processors.scan.models import Result


    class ScanProcessor: ...
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/processors/scan/models.py"
    from enum import StrEnum


    ##### ENUMS #####

    class Mode(StrEnum):
        A = "a"
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    from pkg.processors.scan.models import Mode


    class ScanProcessor:
        mode: Mode
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/models.py"
    """Scan models."""

    from dataclasses import dataclass
    from enum import StrEnum


    ##### ENUMS #####

    class Mode(StrEnum):
        A = "a"


    ##### MODELS #####

    @dataclass
    class Result:
        mode: Mode
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    from pkg.processors.scan.models import Result


    class ScanProcessor: ...
    ```


### `natures.processor-companion`

a companion holds no Processor: the entity lives in `processor.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `processor.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/processors/scan/base.py"
    class BaseProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/wires.py"
    class AskWire: ...


    class AskProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```


### `natures.processor-flat`

a companion of a Processor package is one level: `models/`, `nodes/`, `wires/` and the rest hold modules only, never a folder — fold a deeper tree into the companion's modules, or lift what is an entity of its own out of the package

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module the deeper files fold into, or whether they are an entity of their own, is the author's to say |

=== "Passes"

    ```python title="src/pkg/processors/scan/models/row.py"
    class Row: ...
    ```

    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/scan/models/deep/row.py"
    class Row: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/nodes/deep/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```


### `natures.processor-module`

name the module that holds an entity `processor.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Processor classes is a family and is not judged

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/call.py"
    class CallProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/search.py"
    class SearchProcessor: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/graph.py"
    class ScanProcessor: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/scan/graph.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/scan.py"
    class ScanProcessor: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.processors.scan.graph import ScanProcessor
    import pkg.processors.scan.graph
    ```

    ```python title="src/pkg/processors/scan/graph.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.processors.scan.processor import ScanProcessor
    import pkg.processors.scan.processor
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class ScanResult: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```


### `natures.processor-package`

a processor package holds `processor.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Processor (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.processor] companions = [...]`, `[profiles.processor]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/scan/__init__.py"

    ```

    ```python title="src/pkg/processors/scan/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/processors/scan/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/processors/scan/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/call.py"
    class CallProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/search.py"
    class SearchProcessor: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/processors/scan/queries.py"
    Q = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/scan/helpers.py"
    x = 1
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```


### `natures.processor-single`

a module that holds a Processor holds that one class: each other class goes to the companion it is — the handle the processor hands out open to `handle.py`, a corrected third-party class to `vendor.py`, a wire to `wires.py`, a model or an enum to `models.py`, a family's abstract base to `base.py`, another Processor to a module of its own; the finding names the companion the class reads as

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the split routes every companion to `models.py` only, and which companion a class is (the handle above all) is read off its shape, never proven: the move is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/scan/models.py"
    class Row: ...


    class Page: ...
    ```

    ```python title="src/pkg/processors/scan/processor.py"
    class ScanProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/catalog.py"
    class CatalogProcessor: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/catalog.py"
    class CatalogProcessor: ...


    class OtherProcessor: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/catalog.py"
    class Row: ...


    class CatalogProcessor: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/processor.py"
    class Page: ...


    class ScanProcessor: ...
    ```


### `natures.tool-companion`

a companion holds no Tool: the entity lives in `tool.py` or in a brand's module, and only `base.py` holds a family's abstract base

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the class is the entity, which then moves to `tool.py`, or a family's base, which moves to `base.py`, is the author's to say |

=== "Passes"

    ```python title="src/pkg/logic/tools/show/cover/base.py"
    class BaseTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/wires.py"
    class AskWire: ...


    class AskTool: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/nodes/read.py"
    class ReadTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```


### `natures.tool-module`

name the module that holds an entity `tool.py`, never its own name nor a free word like `graph.py`; the unsafe fix renames it and rewrites every importer and patch string; a folder of several Tool classes is a family and is not judged

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class CoverResult: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/call.py"
    class CallTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/search.py"
    class SearchTool: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/tools/show/cover/graph.py"
    class CoverTool: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/tools/show/cover/graph.py"
    class CoverTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class CoverResult: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/cover.py"
    class CoverTool: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.logic.tools.show.cover.graph import CoverTool
    import pkg.logic.tools.show.cover.graph
    ```

    ```python title="src/pkg/logic/tools/show/cover/graph.py"
    class CoverTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class CoverResult: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.logic.tools.show.cover.tool import CoverTool
    import pkg.logic.tools.show.cover.tool
    ```

    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class CoverResult: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```


### `natures.tool-package`

a tool package holds `tool.py` and its declared companions, each `<stem>.py` or `<stem>/`: by default models, ports, wires, auth, bank, vendor, base, handle, nodes; a module or a folder holding a Tool (a brand, a brand's package, a category) stands beside them; any other entry is named by the companion it is, and when none fits STOP: ask the project's owner before a new companion is declared in pyproject (`[tool.law.profiles.tool] companions = [...]`, `[profiles.tool]` in law.toml), so that it is known

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which companion a free module is, or whether a new one is declared, is the owner's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/tools/show/cover/__init__.py"

    ```

    ```python title="src/pkg/logic/tools/show/cover/handle.py"
    class Session: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/models.py"
    class Row: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/nodes/read.py"
    class ReadNode: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/ports.py"
    class Read: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/wires.py"
    class AskWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/call.py"
    class CallTool: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/search.py"
    class SearchTool: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/tools/show/cover/queries.py"
    Q = 1
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/tools/show/cover/helpers.py"
    x = 1
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/tools/show/cover/enums.py"
    class Mode: ...
    ```

    ```python title="src/pkg/logic/tools/show/cover/tool.py"
    class CoverTool: ...
    ```


### `natures.wire-home`

a wire, named `*Wire` — a request a wire protocol is asked with or the answer it gives — lives in `wires.py` beside the entity that speaks it, or in `wires/<api>.py` past the measure; never in a module of its own beside the brands, nor in the entity's module

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which wires module the class joins, and the imports that follow it, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/wires.py"
    class AskWire(msgspec.Struct): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/insurer/azd/wires/car.py"
    class LeadAskWire: ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/forms/answer.py"
    class Wire(StrEnum): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/insurer/azs/soap.py"
    class EnvelopeWire: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/model/decide/gemini/driver.py"
    class AskWire(msgspec.Struct): ...


    class GeminiDecideDriver: ...
    ```


### `ost.agnostic-outside-ops`

agnostic logic lives in `ops/`: hashing, Unicode folding, compression and keyed digests read no domain (a bare `base64` call at a wire border is no tool, and is let through), and written in the business they are written twice, a text fold here and a digest there, each a little different; move the tool to its category, `ops/hash.py`, `ops/crypto.py`, `ops/lexical.py`, and call it — but a digest or a key already persisted, sent or checkpointed must not change a byte when it moves

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — some digests are persisted, sent or checkpointed and must not change a byte; which tool joins which category is read from what it does |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ops/hash.py"
    import hashlib


    def hash_content(data: bytes) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/forms/fold.py"
    from pkg.ops.lexical import lexical_fold
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/gate/identity/jwks/driver.py"
    import base64
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/forms/fold.py"
    import unicodedata
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/engine.py"
    from hashlib import sha256
    ```


### `ost.attributes-on-top`

a class's attributes sit above its first method, but one whose value reads a method above it

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | `safe` |

=== "Passes"

    **Case 1**
    ```python
    class A:
        """Doc."""

        size: int = 1

        def run(self): ...
    ```

    **Case 2**
    ```python
    class A:
        def run(self): ...

        __call__ = run
    ```

    **Case 3**
    ```python
    class A:
        def _size_get(self): ...

        size = property(_size_get)
    ```

    **Case 4**
    ```python
    class A:
        def run(self): ...

        class Inner:
            x = 1
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A:
        def run(self): ...

        size: int = 1
    ```

    **Case 2**
    ```python
    class A:
        def run(self): ...

        class Inner:
            def run(self): ...

            size = 1
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    class A:
        """Doc."""

        def run(self): ...

        ### the size.
        size: int = 1
    ```

    **Case 2**
    ```python
    class A:
        def run(self): ...

        size = 1
    ```

    **Case 3**
    ```python
    class A:
        limit = 2

        def run(self): ...

        def close(self): ...

        size = 1
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    class A:
        """Doc."""

        ### the size.
        size: int = 1

        def run(self): ...
    ```

    **Case 2**
    ```python
    class A:
        size = 1

        def run(self): ...
    ```

    **Case 3**
    ```python
    class A:
        limit = 2
        size = 1

        def run(self): ...

        def close(self): ...
    ```


### `ost.class-docstring`

every class says what it is: a public class has a docstring

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — a docstring is its author's: only they know what the class is |

=== "Passes"

    **Case 1**
    ```python
    class A:
        """An A."""
    ```

    **Case 2**
    ```python
    class _Hidden: ...
    ```

=== "Breaks"

    ```python
    class A: ...
    ```


### `ost.class-sections`

a class with private and public methods heads them `##### PRIVATE #####` and `##### PUBLIC #####`, split by a 60-`#` rule

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    X: Final = 1


    class A:
        """Doc."""

        def __init__(self): ...

        ##### PRIVATE #####

        def _run_x(self): ...

        ############################################################

        ##### PUBLIC #####

        def run(self):
            """Run."""
    ```

    **Case 2**
    ```python
    class A:
        def _run_x(self): ...

        def __init__(self): ...
    ```

    **Case 3**
    ```python
    class A:
        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A:
        ##### PRIVATE #####

        def _run_x(self): ...

        ############################################################

        ##### PUBLIC #####

        def run(self): ...

        def _run_y(self): ...
    ```

    **Case 2**
    ```python
    class A:
        def _run_x(self): ...

        def run(self): ...
    ```

    **Case 3**
    ```python
    class A:
        ##### PRIVATE #####

        def _run_x(self): ...

        ##### PUBLIC #####

        def run(self): ...
    ```

    **Case 4**
    ```python
    class A:
        ##### PRIVATE METHODS #####

        def _run_x(self): ...

        ############################################################

        ##### PUBLIC METHODS #####

        def run(self): ...
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    class A:
        """Doc."""

        def __init__(self): ...

        def run(self):
            """Run."""

        ### the size, raw.
        @property
        def _run_x(self): ...
    ```

    **Case 2**
    ```python
    class A:
        ##### PRIVATE METHODS #####

        def _run_x(self): ...

        ##### PUBLIC METHODS #####

        def run(self): ...

        def __aenter__(self): ...
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    class A:
        """Doc."""

        def __init__(self): ...

        ##### PRIVATE #####

        ### the size, raw.
        @property
        def _run_x(self): ...

        ############################################################

        ##### PUBLIC #####

        def run(self):
            """Run."""
    ```

    **Case 2**
    ```python
    class A:
        ##### PRIVATE #####

        def _run_x(self): ...

        ############################################################

        ##### PUBLIC #####

        def run(self): ...

        def __aenter__(self): ...
    ```


### `ost.comment-form`

comments are banned: only `##### SECTION #####`, a bare `#` rule, `### One-line reason.` and tool directives

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a chatty comment is either deleted or rewritten as a reason, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python
    ##### PUBLIC #####
    ```

    **Case 2**
    ```python
    #
    ```

    **Case 3**
    ```python
    ### The bucket stores raw frames.
    ```

    **Case 4**
    ```python
    x = 1  # noqa: E501 — the URL
    ```

    **Case 5**
    ```python
    x = (1, 2)  # fmt: skip
    ```

    **Case 6**
    ```python
    x = 1  # pragma: no cover
    ```

    **Case 7**
    ```python
    x = 1  # pragma: allowlist secret
    ```

    **Case 8**
    ```python
    x: object = 1  # ast-grep-ignore: object-annotation
    ```

    **Case 9**
    ```python
    # ast-grep-ignore: any-annotation
    ```

    **Case 10**
    ```python
    x: Any = 1  # law: ignore[symbolon.no-any-field]
    ```

    **Case 11**
    ```python
    key = 'abc'  # gitleaks:allow
    ```

    **Case 12**
    ```python
    x = 1  # type: ignore[assignment]
    ```

    **Case 13**
    ```python title="tests/resources/sample/src/app.py"
    from wreq import Client  # the transport
    ```

    **Case 14**
    ```python
    # /// script
    # requires-python = ">=3.12"
    # dependencies = [
    #   "uv",
    # ]
    # ///
    import sys
    ```

=== "Breaks"

    **Case 1**
    ```python
    # a chatty comment
    ```

    **Case 2**
    ```python
    # note
    # /// script
    # x = 1
    # ///
    # a chatty comment after the block
    ```

    **Case 3**
    ```python
    # /// script
    # x = 1
    import sys
    # a chatty comment
    ```

    **Case 4**
    ```python
    x = 1  # explains the obvious
    ```

    **Case 5**
    ```python
    ## half a section
    ```


### `ost.constant-case`

a module-level constant (a literal, or anything Final) is named in CAPITALS; a singleton instance (`logger = LazyLogger(...)`, `settings = Settings()`) is no constant: lower case and no Final

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — renaming the constant rewrites every reader of it, across modules a single-file edit cannot see |

=== "Passes"

    **Case 1**
    ```python
    LIMIT: Final = 30
    ```

    **Case 2**
    ```python
    _COLOR: Final[re.Pattern[str]] = re.compile(r'#[0-9a-f]{6}')
    ```

    **Case 3**
    ```python
    _LIMIT = 30
    ```

    **Case 4**
    ```python
    MORNING, NIGHT = 6, 21
    ```

    **Case 5**
    ```python
    settings = Settings()
    ```

    **Case 6**
    ```python
    logger = LazyLogger(ELogger.load)
    ```

    **Case 7**
    ```python
    first, second = make(), make()
    ```

    **Case 8**
    ```python
    setup = ELogger.setup
    ```

    **Case 9**
    ```python
    ELogger = beartype(ELogger)
    ```

=== "Breaks"

    **Case 1**
    ```python
    limit = 30
    ```

    **Case 2**
    ```python
    label: Final = Text.GREETING
    ```

    **Case 3**
    ```python
    morning, NIGHT = 6, 21
    ```

    **Case 4**
    ```python
    names = frozenset({'a'})
    ```

    **Case 5**
    ```python
    logger: Final[LazyLogger] = LazyLogger(ELogger.load)
    ```


### `ost.constants-on-top`

constants sit on top: no module-level assignment or `type` alias below the first class or function, but one whose value or annotation reads a definition above it (a runtime checker evaluates the annotation at assignment)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | `safe` |

=== "Passes"

    **Case 1**
    ```python
    LIMIT: Final = 1


    class A: ...
    ```

    **Case 2**
    ```python
    """Doc."""

    import a

    X = 1
    type Alias = int


    def run(): ...
    ```

    **Case 3**
    ```python
    class RiskWire:
        @staticmethod
        def key(value): ...


    RISKS: Final = MappingProxyType({1: (("use", RiskWire.key),)})
    FIELDS: Final = MappingProxyType({name: fact for codes in RISKS.values() for fact, name in codes})
    ```

    **Case 4**
    ```python
    async def lifespan(app): ...


    app = FastAPI(lifespan=lifespan)
    ```

    **Case 5**
    ```python
    class ELogger: ...


    ELogger = beartype(ELogger)
    ```

    **Case 6**
    ```python
    class A: ...


    type Alias = list[A]
    ```

    **Case 7**
    ```python
    class A: ...


    if TYPE_CHECKING:
        X = 1
    ```

    **Case 8**
    ```python
    class TurnContext: ...


    TURN: Final[ContextVar[TurnContext | None]] = ContextVar('turn', default=None)
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A: ...
    X: Final = 1
    ```

    **Case 2**
    ```python
    def run(): ...


    type Alias = int
    ```

    **Case 3**
    ```python
    class A: ...


    logger = structlog.get_logger()
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    """Doc."""

    from typing import Final

    LIMIT: Final = 1


    class A: ...


    ### the second.
    X: Final = 2  # noqa: E501
    ```

    **Case 2**
    ```python
    from typing import Final

    ##### WIRES #####


    class A: ...


    X: Final = 1


    class B: ...


    type Y = int
    ```

    **Case 3**
    ```python
    class A: ...


    X = 1
    ```

    **Case 4**
    ```python
    """Doc."""

    from typing import Final

    ##### SOURCES #####


    class DocumentSource: ...


    ##### PRODUCTS #####

    ### the prefix of a product key.
    PRODUCT: Final[str] = "product:"


    class CatalogSource: ...
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    """Doc."""

    from typing import Final

    LIMIT: Final = 1
    ### the second.
    X: Final = 2  # noqa: E501


    class A: ...
    ```

    **Case 2**
    ```python
    from typing import Final

    X: Final = 1
    type Y = int

    ##### WIRES #####


    class A: ...


    class B: ...
    ```

    **Case 3**
    ```python
    X = 1


    class A: ...
    ```

    **Case 4**
    ```python
    """Doc."""

    from typing import Final

    ### the prefix of a product key.
    PRODUCT: Final[str] = "product:"

    ##### SOURCES #####


    class DocumentSource: ...


    ##### PRODUCTS #####


    class CatalogSource: ...
    ```


### `ost.folder-vocabulary`

folders come from the lexicon: `core/` is `infra/`, `backends/`, `clients/` and `gateways/` are `providers/`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — what the folder held is infra, a provider or a class of its own, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/infra/context.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/core/context.rs"
    pub struct Context;
    ```

=== "Breaks"

    ```python title="src/pkg/core/context.py"
    x = 1
    ```


### `ost.imports-at-top`

imports sit at the top: never `# noqa: E402`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the late import is there to dodge an order or a cycle, and removing the pragma alone only moves the failure |

=== "Passes"

    ```python
    x = 1  # noqa: E501 — the URL
    ```

=== "Breaks"

    **Case 1**
    ```python
    from a import b  # noqa: E402
    ```

    **Case 2**
    ```python
    import a  # noqa: F401, E402
    ```


### `ost.logic-in-class`

logic lives in its class: a module-level function exists only in ops/, operational/ or as a dispatch handler

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — which class owns the function, or which ops/ category it belongs to, is a design decision |

=== "Passes"

    **Case 1**
    ```python
    class A:
        def run(self): ...
    ```

    **Case 2**
    ```python
    @ovld
    def render(node: Text) -> str: ...
    ```

    **Case 3**
    ```python
    @render.register
    def text(node: Text) -> str: ...
    ```

    **Case 4**
    ```python
    @app.command()
    def serve() -> None: ...
    ```

    **Case 5**
    ```python
    @asynccontextmanager
    async def lifespan(app): ...
    ```

    **Case 6**
    ```python title="src/pkg/api/deps.py"
    def caller(request): ...
    ```

    **Case 7**
    ```python title="src/pkg/cli/commands/serve.py"
    def serve(): ...
    ```

    **Case 8**
    ```python title="src/pkg/transforms/openhuman.py"
    def search_providers(value, ctx): ...
    ```

    **Case 9**
    ```python title="src/pkg/mcp/tools/archive.py"
    async def archive_find(query: str) -> str: ...
    ```

    **Case 10**
    ```python title="src/pkg/worker/jobs.py"
    async def ingest(job: Job) -> None: ...
    ```

    **Case 11**
    ```python
    def body_json(x): ...

    def body_ndjson(x): ...

    BODIES: Final[Mapping[str, Callable]] = MappingProxyType({'json': body_json, 'ndjson': body_ndjson})
    ```

=== "Breaks"

    **Case 1**
    ```python
    def helper(): ...
    ```

    **Case 2**
    ```python
    async def fetch(): ...
    ```

    **Case 3**
    ```python
    @cache
    def helper(): ...
    ```

    **Case 4**
    ```python
    @cache
    def helper(): ...

    TABLE: Final = MappingProxyType({'a': other})
    ```


### `ost.logic-root`

logic/ holds the business, one directory per category, and the note of what it is for

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — a loose module in logic/ belongs to a category nobody has named yet |

=== "Passes"

    ```python title="src/pkg/logic/minutes/runner.py"
    class MinuteRunner: ...
    ```

=== "Breaks"

    ```python title="src/pkg/logic/loose.py"
    x = 1
    ```

    ```python title="src/pkg/logic/minutes/runner.py"
    class MinuteRunner: ...
    ```


### `ost.method-docstring`

every public method says what it does: it has a docstring (an `@overload`, a setter and a `Protocol` stub whose body is `...` are exempt: its class documents it)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — a docstring is its author's: only they know what the method does |

=== "Passes"

    **Case 1**
    ```python
    class A:
        """An A."""

        def run(self) -> None:
            """Run."""

        def _run_x(self) -> None: ...
    ```

    **Case 2**
    ```python
    from typing import overload


    class A:
        """An A."""

        @overload
        def get(self, key: int) -> int: ...
        @overload
        def get(self, key: str) -> str: ...
        def get(self, key: int | str) -> int | str:
            """The value of a key."""
            return key

        @property
        def size(self) -> int:
            """The size."""
            return 1

        @size.setter
        def size(self, value: int) -> None: ...
    ```

    **Case 3**
    ```python
    from typing import Protocol


    class RunPort(Provider, Protocol):
        """What runs."""

        async def run(self, key: str) -> bytes: ...
        def stop(self) -> None:
            ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A:
        """An A."""

        def run(self) -> None: ...
    ```

    **Case 2**
    ```python
    class P(Protocol):
        """A P."""

        def run(self) -> int:
            return 1
    ```


### `ost.module-level-import`

imports sit at module level: one inside a function hides a cycle, and the cycle is the bug

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the import moves to the top only once the cycle it dodged is broken |

=== "Passes"

    ```python
    import json


    def load(text: str) -> object:
        return json.loads(text)
    ```

=== "Breaks"

    ```python
    def load(text: str) -> object:
        import json

        return json.loads(text)
    ```


### `ost.no-global-stmt`

no `global`: module state is a branch of the state tree, never rebound from a function

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the rebound name has to become a branch of the state tree |

=== "Passes"

    ```python
    def bump(count: int) -> int:
        return count + 1
    ```

=== "Breaks"

    ```python
    COUNT = 0


    def bump() -> None:
        global COUNT
        COUNT += 1
    ```


### `ost.no-init`

no `__init__.py`: the tree is a namespace package, a folder is a package by its path

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `safe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/models.py"
    x = 1
    ```

    ```python title="tests/resources/transpile/plugins/intake/__init__.py"
    """A fixture plugin."""
    ```

=== "Breaks"

    ```python title="src/pkg/__init__.py"

    ```

    ```python title="src/pkg/models.py"
    x = 1
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/__init__.py"

    ```

    ```python title="src/pkg/models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/models.py"
    x = 1
    ```

    ```python title="src/pkg/sub/__init__.py"
    """The sub package."""
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/models.py"
    x = 1
    ```


### `ost.no-loose-private`

no loose private helpers: a module-level function is public, or it is a private method of its class

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the helper moves into the class whose public it serves, and only the call graph and its author can name that class |

=== "Passes"

    **Case 1**
    ```python
    def text_clean(): ...
    ```

    **Case 2**
    ```python
    class A:
        def _run_fetch(self): ...
    ```

    **Case 3**
    ```python
    @singledispatch
    def _leaf(value): ...

    @_leaf.register(int)
    def _leaf_int(value: int): ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    def _helper(): ...
    ```

    **Case 2**
    ```python
    @cache
    def _helper(): ...
    ```


### `ost.no-mutable-global`

no mutable module state: a frozen value (tuple, frozenset, MappingProxyType) or a branch of the state tree

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — freezing breaks any writer of the global, and a written one has to become a branch of the state tree |

=== "Passes"

    **Case 1**
    ```python
    NAMES = frozenset({'a'})
    ```

    **Case 2**
    ```python
    TABLE = MappingProxyType({'a': 1})
    ```

    **Case 3**
    ```python
    __all__ = ['a']
    ```

    **Case 4**
    ```python
    TABLE: Final[Mapping[str, int]] = {'a': 1}
    ```

    **Case 5**
    ```python
    NAMES: Final[Sequence[str]] = ['a']
    ```

    **Case 6**
    ```python
    KINDS: Final[Set[str]] = {'a'}
    ```

=== "Breaks"

    **Case 1**
    ```python
    CACHE = {}
    ```

    **Case 2**
    ```python
    seen = set()
    ```

    **Case 3**
    ```python
    ITEMS: list[str] = []
    ```

    **Case 4**
    ```python
    TABLE: Final[dict[str, int]] = {'a': 1}
    ```


### `ost.no-relative-import`

imports are absolute, spelled in full from the root: never `from .`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `safe` |

=== "Passes"

    ```python
    from pkg.sibling import thing
    ```

=== "Breaks"

    **Case 1**
    ```python
    from ..parent import thing
    ```

    **Case 2**
    ```python
    from . import thing
    ```

    **Case 3**
    ```python
    from .sibling import thing
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    from . import thing
    from .sibling import other
    from ..parent import (
        a,
        b,
    )
    ```

    **Case 2**
    ```python
    from .sibling import thing
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    from pkg.sub import thing
    from pkg.sub.sibling import other
    from pkg.parent import (
        a,
        b,
    )
    ```

    **Case 2**
    ```python
    from pkg.sub.sibling import thing
    ```


### `ost.no-stray-dir`

a folder holds something: one left with nothing but its `__pycache__` is what a moved or deleted module leaves behind — remove it, so no later module lands in a path nobody planned

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the folder holds no file, so whether it is a leftover or a place held for a module about to land is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/forms/base.py"
    class Form: ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/forms/__pycache__/base.cpython-313.pyc"
    x
    ```

    ```python title="src/pkg/logic/forms/base.py"
    class Form: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/cards/base.py"
    class Card: ...
    ```

    ```python title="src/pkg/logic/forms/__pycache__/base.cpython-313.pyc"
    x
    ```

    **Case 2**
    ```python title="src/pkg/logic/cards/base.py"
    class Card: ...
    ```

    ```python title="tests/unit/pkg/old/__pycache__/test_gone.cpython-313.pyc"
    x
    ```


### `ost.no-toplevel-adapters`

no top-level `adapters/`: directly under the package it is `providers/adapters/`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    ```python title="src/pkg/providers/adapters/agui.py"
    x = 1
    ```

=== "Breaks"

    ```python title="src/pkg/adapters/agui.py"
    x = 1
    ```

=== "Fixed — before"

    ```python title="src/pkg/adapters/agui.py"
    x = 1
    ```

    ```python title="src/pkg/adapters/store/redis.py"
    from pkg.adapters.agui import x
    ```

    ```python title="src/pkg/app.py"
    from pkg.adapters.store.redis import x
    import pkg.adapters.agui
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.providers.adapters.store.redis import x
    import pkg.providers.adapters.agui
    ```

    ```python title="src/pkg/providers/adapters/agui.py"
    x = 1
    ```

    ```python title="src/pkg/providers/adapters/store/redis.py"
    from pkg.providers.adapters.agui import x
    ```


### `ost.no-twin-class`

a class name is written once in a layer: two modules of `logic/`, of `api/`, of `models/` writing `Form` or `Held` are two concepts under one word (or one concept written twice), and an import of either reads as the other — one word per concept, so the second is renamed for what it is, or the two become one

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — whether the twins are one concept to merge or two to tell apart by name is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/ask/form.py"
    class AskForm: ...
    ```

    ```python title="src/pkg/logic/cards/form.py"
    class CardForm: ...
    ```

    **Case 2**
    ```python title="src/pkg/api/held.py"
    class Held: ...
    ```

    ```python title="src/pkg/logic/ask/held.py"
    class Held: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/ask/form.py"
    class Form: ...
    ```

    ```python title="src/pkg/logic/cards/form.py"
    class Form: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/store/psql.py"
    class Row: ...
    ```

    ```python title="src/pkg/providers/drivers/store/redis.py"
    class Row: ...
    ```


### `ost.no-twin-module`

one name, one place: a module `<x>.py` never sits beside a folder `<x>/` — a layer that needs several modules is a folder whose common part is `base.py` (`ports/providers/base.py`), and the module's content moves there

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which of the module's names go to `base.py` and which to the folder's other modules is the author's to say |

=== "Passes"

    ```python title="src/pkg/ports/processors.py"
    class Processor: ...
    ```

    ```python title="src/pkg/ports/providers/base.py"
    class Provider: ...
    ```

    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/models/providers/store.py"
    class Query: ...
    ```

    ```python title="src/pkg/models/providers.py"
    class ProviderSpec: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache/models.py"
    class CacheKey: ...
    ```

    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```


### `ost.private-class-docstring`

every class says what it is, the private ones too: a class named `_Name` opens with a docstring (ruff's D101 reads public classes only)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — a docstring is its author's: only they know what the class is |

=== "Passes"

    **Case 1**
    ```python
    class _Hidden:
        """A hidden thing."""
    ```

    **Case 2**
    ```python
    class A: ...
    ```

    **Case 3**
    ```python
    class _Hidden:
        """A hidden thing."""

        x: int = 1
    ```

=== "Breaks"

    **Case 1**
    ```python
    class _Hidden: ...
    ```

    **Case 2**
    ```python
    class _Hidden:
        x: int = 1
    ```

    **Case 3**
    ```python
    class _Hidden:
        x: int = 1

        """Not first."""
    ```


### `ost.private-lineage`

a private method is `_<public>_<what>` or `_common_<what>`: it names the public it serves

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `members` |
| Fix | none — which public a private serves is the author's to name, and the rename rewrites every caller |

=== "Passes"

    **Case 1**
    ```python
    class Framework:
        def run(self): ...


    class Kept(Framework):
        def _run_fetch(self): ...
        def _enter_pool(self): ...
        def _common_log(self): ...
        async def __aenter__(self): ...
    ```

    **Case 2**
    ```python
    class Registered:
        def _init_subclass_register(cls): ...
        def __init_subclass__(cls): ...
    ```

    **Case 3**
    ```python
    class Root:
        def run(self): ...


    class Middle(Root): ...


    class Leaf(Middle):
        def _run_fetch(self): ...
    ```

    **Case 4**
    ```python
    class Cache:
        @property
        def _size_raw(self): ...
        @staticmethod
        async def _common_clock(): ...
        def __run_fetch(self): ...
        @property
        def size(self): ...
        def run(self): ...
    ```

    **Case 5**
    ```python
    class Base:
        def run(self): ...


    class Checked(Base):
        @field_validator("name")
        def _name_strip(cls, value): ...
    ```

    **Case 6**
    ```python
    from enum import StrEnum


    class Wear(StrEnum):
        ONE = "one"

        def _holds_search(self): ...
        def holds(self): ...
    ```

    **Case 7**
    ```python
    from pydantic import BaseModel


    class Model(BaseModel):
        def _unjudged(self): ...
    ```

    **Case 8**
    ```python
    class Empty:
        size: int = 1
    ```

=== "Breaks"

    **Case 1**
    ```python
    class Kept:
        def _orphan(self): ...
        def run(self): ...
    ```

    **Case 2**
    ```python
    class Bare:
        def _run(self): ...
        def run(self): ...
    ```

    **Case 3**
    ```python
    class Outer:
        def run(self): ...

        class Inner:
            def _run_fetch(self): ...
    ```

    **Case 4**
    ```python
    class Root:
        def run(self): ...


    class Leaf(Root):
        @staticmethod
        async def _go_fetch(): ...
    ```


### `ost.privates-first`

a class body holds its private methods first, its public ones after

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `members` |
| Fix | none — moving a method across a class body reorders its sections, which only its author lays out |

=== "Passes"

    **Case 1**
    ```python
    class Kept:
        def _run_fetch(self): ...
        def __init__(self): ...
        def run(self): ...
        def __repr__(self): ...
    ```

    **Case 2**
    ```python
    class Checked(BaseModel):
        def run(self): ...
        @field_validator("name")
        def _name_strip(cls, value): ...
    ```

    **Case 3**
    ```python
    class Empty:
        size: int = 1
    ```

=== "Breaks"

    **Case 1**
    ```python
    class Kept:
        def run(self): ...
        def _run_late(self): ...
    ```

    **Case 2**
    ```python
    from enum import StrEnum


    class Wear(StrEnum):
        ONE = "one"

        def holds(self): ...
        def _holds_search(self): ...
    ```

    **Case 3**
    ```python
    class Sized:
        @property
        def size(self): ...
        @property
        def _size_raw(self): ...
    ```


### `ost.public-section`

a class of more than two public methods and no private one heads them `##### PUBLIC #####`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | `safe` |

=== "Passes"

    **Case 1**
    ```python
    class Latency:
        def __init__(self) -> None: ...

        def __enter__(self) -> None: ...

        def __exit__(self, *args: object) -> None: ...

        @property
        def seconds(self) -> float: ...
    ```

    **Case 2**
    ```python
    class A:
        def __init__(self): ...

        ##### PUBLIC #####

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

    **Case 3**
    ```python
    class A:
        def __init__(self): ...

        def run(self): ...

        def close(self): ...
    ```

    **Case 4**
    ```python
    class A:
        def _run_x(self): ...

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

    **Case 5**
    ```python
    class A:
        @property
        def size(self): ...

        @size.setter
        def size(self, value): ...

        def run(self): ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A:
        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

    **Case 2**
    ```python
    class A:
        ##### PUBLIC METHODS #####

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    class A:
        """Doc."""

        def __init__(self): ...

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

    **Case 2**
    ```python
    class A:
        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    class A:
        """Doc."""

        def __init__(self): ...

        ##### PUBLIC #####

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```

    **Case 2**
    ```python
    class A:
        ##### PUBLIC #####

        def run(self): ...

        def close(self): ...

        def open(self): ...
    ```


### `ost.shared-word`

`common`, `utils`, `helpers` and `misc` are drawers, at every level: what two or more siblings read lives in `shared/` (`models/shared/`, `logic/domains/shared/`), the house's one word for it; what one reads moves beside it — rename `common` to `shared` when two or more read it, and count them as `natures.shared-serves` does

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether two or more siblings read the piece, so it is shared, or one does and it moves beside it, is read from its importers |

=== "Passes"

    ```python title="src/pkg/logic/domains/shared/basic.py"
    class Basic: ...
    ```

    ```python title="src/pkg/models/shared/catalog/edition.py"
    class Edition: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/domains/common/basic.py"
    class Basic: ...
    ```

    **Case 2**
    ```python title="src/pkg/utils/text.py"
    x = 1
    ```

    **Case 3**
    ```python title="src/pkg/engines/helpers.py"
    x = 1
    ```

    **Case 4**
    ```python title="src/pkg/misc/x.py"
    x = 1
    ```


### `ost.single-word-module`

a module or package is one word: an underscore in a name is a folder that was not created

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/ui/node_modules/some_pkg/index.py"
    x = 1
    ```

    ```python title="tests/integration/pkg/logic/cassettes/test_agent/a.py"
    x = 1
    ```

    ```python title="tests/unit/pkg/api/__snapshots__/test_pipelines/a.py"
    x = 1
    ```

=== "Breaks"

    ```python title="src/pkg/my_models.py"
    x = 1
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/app.py"
    from pkg.my_models import x
    import pkg.my_models
    ```

    ```python title="src/pkg/my_models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/app.py"
    from pkg import doc_loader_cache
    ```

    ```python title="src/pkg/doc_loader_cache.py"
    x = 1
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/app.py"
    from pkg.my.models import x
    import pkg.my.models
    ```

    ```python title="src/pkg/my/models.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/app.py"
    from pkg.doc.loader import cache as doc_loader_cache
    ```

    ```python title="src/pkg/doc/loader/cache.py"
    x = 1
    ```


### `ost.state-mirrors-layer`

a layer's state branch names only what exists in the layer it stands for: each attribute of `<Layer>State` in `state/<layer>.py` is a module or a folder of `<layer>/`, never a ghost branch; an attribute typed by a class imported from outside the package (a dependency's entity, built at the root) is lent, and owes no module; an attribute typed by a class declared in the same file is a sub-branch, which still names a module or a folder of the layer, and whose own attributes are judged the same way against that folder, down as far as the folders go; a sub-branch whose every attribute is lent is itself lent; a mapping (`Mapping`, `MutableMapping`, `dict`, `MappingProxyType`) is judged by its values alone, its key is an index and never a branch, so `Mapping[Graph, Viewer]` is lent when `Viewer` is a dependency's, whatever `Graph` is

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `parity` |
| Fix | none — a ghost branch is a module not yet written or a name gone stale, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/engines/helper.py"
    x = 1
    ```

    ```python title="src/pkg/engines/lock.py"
    class LockEngine: ...
    ```

    ```python title="src/pkg/state/engines.py"
    class EnginesState:
        cache: CacheEngine
        lock: LockEngine
    ```

    **Case 2**
    ```python title="src/pkg/logic/memory/archive/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        memory: MemoryState
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/state/processors.py"
    from findrlib.processors.document import DocumentProcessor


    class ProcessorsState:
        doc: DocumentProcessor
        scan: ScanProcessor
    ```

    **Case 4**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/state/engines.py"
    class EnginesState:
        cache: CacheEngine


    class CacheState:
        ghost: int
    ```

    **Case 5**
    ```python title="src/pkg/logic/infra/graph.py"
    class GraphRunner: ...
    ```

    ```python title="src/pkg/logic/infra/ports.py"
    class SalePort: ...
    ```

    ```python title="src/pkg/logic/infra/sale/runner.py"
    class SaleRunner: ...
    ```

    ```python title="src/pkg/logic/memory/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        memory: MemoryState
        infra: LogicInfraState | None


    class LogicInfraState:
        graph: GraphRunner
        sale: SaleRunner
    ```

    **Case 6**
    ```python title="src/pkg/logic/infra/sale/runner.py"
    class SaleRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        infra: InfraState


    class InfraState:
        sale: SaleState


    class SaleState:
        runner: SaleRunner
    ```

    **Case 7**
    ```python title="src/pkg/logic/infra/sale.py"
    class SaleRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    from findrlib.ports.model import ChatPort


    class LogicState:
        infra: InfraState


    class InfraState:
        chat: ChatPort
        sale: SaleRunner
    ```

    **Case 8**
    ```python title="src/pkg/logic/memory/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    from collections.abc import Mapping
    from findrlib.ports.view import Viewer
    from pkg.logic.graph import Graph


    class LogicState:
        viewers: Mapping[Graph, Viewer]
        memory: MemoryState
    ```

    **Case 9**
    ```python title="src/pkg/state/logic.py"
    from collections.abc import Mapping
    from findrlib.ports.view import Viewer
    from pkg.logic.graph import Graph


    class LogicState:
        viewers: Mapping[Graph, Mapping[Graph, Viewer]] | None
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/memory/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    from collections.abc import Mapping
    from pkg.logic.graph import Graph, Viewer


    class LogicState:
        viewers: Mapping[Graph, Viewer]
    ```

    **Case 2**
    ```python title="src/pkg/logic/memory/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    from collections.abc import Mapping
    from findrlib.ports.view import Viewer
    from pkg.logic.graph import Graph


    class LogicState:
        viewers: Mapping[Viewer, Graph]
    ```

    **Case 3**
    ```python title="src/pkg/logic/infra/graph.py"
    class GraphRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        infra: InfraState


    class InfraState:
        graph: GraphRunner
        ghost: GhostRunner
    ```

    **Case 4**
    ```python title="src/pkg/logic/infra/graph.py"
    class GraphRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    from findrlib.ports.model import ChatPort


    class LogicState:
        infra: InfraState


    class InfraState:
        chat: ChatPort
        ghost: GhostRunner
    ```

    **Case 5**
    ```python title="src/pkg/logic/infra/graph.py"
    class GraphRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        ghost: GhostState


    class GhostState: ...
    ```

    **Case 6**
    ```python title="src/pkg/logic/infra/graph.py"
    class GraphRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        ghost: InfraState


    class InfraState:
        graph: GraphRunner
    ```

    **Case 7**
    ```python title="src/pkg/processors/scan.py"
    class ScanProcessor: ...
    ```

    ```python title="src/pkg/state/processors.py"
    from pkg.processors.ghost import GhostProcessor


    class ProcessorsState:
        ghost: GhostProcessor
    ```

    **Case 8**
    ```python title="src/pkg/engines/models.py"
    class Spec: ...
    ```

    ```python title="src/pkg/state/engines.py"
    class EnginesState:
        models: int
    ```

    **Case 9**
    ```python title="src/pkg/logic/memory/find.py"
    class FindRunner: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState:
        memory: MemoryState
        ghost: Ghost
    ```

    **Case 10**
    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

    ```python title="src/pkg/state/engines.py"
    def build() -> None: ...
    ```

    **Case 11**
    ```python title="src/pkg/state/engines.py"
    class EnginesState:
        cache: CacheEngine
    ```


### `ost.state-mirrors-process`

the process state holds one branch per layer: each attribute of `ProcessState` in `state/process.py` is another module of `state/`, never a ghost, `api` included (`state/api.py` holds the `ApiState` mirroring `api/`; the framework's own state lives in `api/`, never in `state/`); `process` is not its own branch

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `parity` |
| Fix | none — a ghost branch is a layer whose state module is not yet written or a name gone stale, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    ```python title="src/pkg/state/logic.py"
    class LogicState: ...
    ```

    ```python title="src/pkg/state/process.py"
    class ProcessState:
        engines: Branch[EnginesState]
        logic: Branch[LogicState]
    ```

    **Case 2**
    ```python title="src/pkg/state/api.py"
    class ApiState: ...
    ```

    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    ```python title="src/pkg/state/process.py"
    class ProcessState:
        engines: Branch[EnginesState]
        api: Branch[ApiState]
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    ```python title="src/pkg/state/process.py"
    class ProcessState:
        engines: Branch[EnginesState]
        api: Branch[ApiState]
    ```

    **Case 2**
    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    ```python title="src/pkg/state/process.py"
    class ProcessState:
        engines: Branch[EnginesState]
        ghost: Branch[GhostState]
    ```

    **Case 3**
    ```python title="src/pkg/state/engines.py"
    class EnginesState: ...
    ```

    ```python title="src/pkg/state/process.py"
    class ProcessState:
        engines: Branch[EnginesState]
        providers: Branch[ProvidersState]
    ```


### `ost.state-mirrors-providers`

the providers branch is cut by category of service, as the ports are: each attribute of `ProvidersState` in `state/providers.py` is a category of `ports/providers/<category>.py`, never a nature (`drivers`, `adapters`) nor a ghost; a provider's nature is its `ProviderSpec`, so swapping a driver for an adapter moves no branch; an attribute typed by a class imported from outside the package is lent, and owes no category; so is a sub-branch declared in the same file, not empty, whose every attribute is lent (a category a dependency provides whole), while one that mixes its own with lent attributes is not

| | |
|---|---|
| Law | 22 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `parity` |
| Fix | none — a ghost branch is a category not yet declared or a name gone stale, and only its author knows which |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ports/providers/base.py"
    class Provider: ...
    ```

    ```python title="src/pkg/ports/providers/speech.py"
    class TranscribePort: ...
    ```

    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    class ProvidersState:
        store: StoreProvider
        speech: SpeechProvider
    ```

    **Case 2**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    from findrlib.providers.drivers.archive import ArchiveDriver


    class ProvidersState:
        archive: ArchiveDriver | None
        store: StoreProvider
    ```

    **Case 3**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    from findrlib.ports.providers.model import ChatPort, DecidePort


    class ProvidersState:
        model: ModelState
        store: StoreProvider


    class ModelState:
        chat: ChatPort
        decide: DecidePort
        fallback: ChatPort | None
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    from findrlib.ports.providers.model import ChatPort


    class ProvidersState:
        model: ModelState


    class ModelState:
        chat: ChatPort
        mine: MineProvider
    ```

    **Case 2**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    class ProvidersState:
        model: ModelState


    class ModelState: ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    class ProvidersState:
        drivers: DriversState
        store: StoreProvider
    ```

    **Case 4**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

    ```python title="src/pkg/state/providers.py"
    class ProvidersState:
        ghost: GhostProvider
    ```


### `stratify.entity-companions`

an entity past its measure becomes a package: `<kind>s/<name>/<kind>.py` and its companions in `<kind>s/<name>/models.py`; the unsafe fix splits the module and rewrites every importer by the name it takes, and is not offered when a companion leans on the module's own names, a top-level statement has effects, or no companion would move

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/scan/ports.py"
    class ScanPort(Protocol): ...


    class Row0: ...


    class Row1: ...


    class Row2: ...


    class Row3: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache.py"
    class C0Engine: ...

    class Row0: ...

    class Row1: ...

    class Row2: ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/scan/graph.py"
    class ScanProcessor: ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/cache.py"
    class Row0: ...

    class Row1: ...

    class Row2: ...

    class Row3: ...
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    import pkg.engines.cache as cache

    row = cache.Row0
    engine = cache.CacheEngine()
    ```

    ```python title="src/pkg/engines/cache.py"
    class Row0: ...


    class Row1: ...


    class Row2: ...


    class Row3: ...


    class CacheEngine:
        row: Row0
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    import pkg.engines.cache.engine as cache_engine
    import pkg.engines.cache.models as cache_models

    row = cache_models.Row0
    engine = cache_engine.CacheEngine()
    ```

    ```python title="src/pkg/engines/cache/engine.py"
    from pkg.engines.cache.models import Row0


    class CacheEngine:
        row: Row0
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class Row0: ...


    class Row1: ...


    class Row2: ...


    class Row3: ...
    ```


### `stratify.entity-lines`

an entity past its measure becomes a package: `<kind>s/<name>/<kind>.py` and its companions in `<kind>s/<name>/models.py`; the unsafe fix splits the module and rewrites every importer by the name it takes, and is not offered when a companion leans on the module's own names, a top-level statement has effects, or no companion would move

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | `unsafe` |

=== "Passes"

    ```python title="src/pkg/engines/cache.py"
    class CacheEngine: ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/cache.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```

=== "Fixed — before"

    ```python title="src/pkg/app.py"
    from pkg.engines.cache import x0, Row
    ```

    ```python title="src/pkg/engines/cache.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    class Row: ...
    ```

=== "Fixed — after"

    ```python title="src/pkg/app.py"
    from pkg.engines.cache.engine import x0
    from pkg.engines.cache.models import Row
    ```

    ```python title="src/pkg/engines/cache/engine.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```

    ```python title="src/pkg/engines/cache/models.py"
    class Row: ...
    ```


### `stratify.folder-kinds`

a folder holds at most 7 flat modules («7 es lo máximo»): past them it is cut into kinds, one subfolder a kind, until 7 or fewer stand flat — at every level, logic/ and the layer roots of entities (engines/, processors/) included — but the trees cut by a closed list (ops/, infra/, infra/config/, the providers' mirrors in models/ and ports/) and by the layers (models/, ports/, api/lifespan/); its companions (models, ports, bank, wires, base, vendor, auth, handle, nodes, state) and its subfolders are not counted

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which kind each module belongs to is the author's design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/state/aivo.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/base.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/held.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/models.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/records/record.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/sale/policy.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/thread/snapshot.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/ops/crypto.py"
    x = 1
    ```

    ```python title="src/pkg/ops/file.py"
    x = 1
    ```

    ```python title="src/pkg/ops/hash.py"
    x = 1
    ```

    ```python title="src/pkg/ops/lexical.py"
    x = 1
    ```

    ```python title="src/pkg/ops/parser.py"
    x = 1
    ```

    ```python title="src/pkg/ops/registry.py"
    x = 1
    ```

    ```python title="src/pkg/ops/time.py"
    x = 1
    ```

=== "Breaks"

    ```python title="src/pkg/logic/state/aivo.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/attached.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/base.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/car.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/choice.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/closed.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/contract.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/draft.py"
    x = 1
    ```

    ```python title="src/pkg/logic/state/held.py"
    x = 1
    ```


### `stratify.logic-companions`

an entity module of `logic/` holds its entity and at most 3 companions: past them it becomes a package, `<name>/` with the entity's file and its companions in `models.py` (and `bank.py`), as every entity does

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | none — which class is the entity, and so which move the split makes, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/ports/tools.py"
    from typing import Protocol


    class ToolPort(Protocol): ...


    class SearchPort(Protocol): ...


    class RunPort(Protocol): ...


    class DeclaredPort(Protocol): ...


    class HitPort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/errors.py"
    class AError(Exception): ...


    class BError(AError): ...


    class CError(AError): ...


    class DError(AError): ...


    class EError(AError): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/state/offers/offer.py"
    class Offers: ...


    class Phase: ...


    class OfferCause: ...


    class Assumption: ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/state/offers/models.py"
    class A: ...


    class B: ...


    class C: ...


    class D: ...


    class E: ...
    ```

=== "Breaks"

    ```python title="src/pkg/logic/state/offer.py"
    class Offers: ...


    class Phase: ...


    class OfferCause: ...


    class Assumption: ...


    class Offer: ...


    class OfferLeft: ...


    class OfferPricing: ...
    ```


### `stratify.module-lines`

no module of the project is past 500 lines, whatever its category — a tool, a middleware, a domain, a card, an agent, an api, an op: past its measure it is a package, `<name>/` with the entity's file and its companions beside it, or two entities; providers, engines and processors are stratify.entity-lines', models and nodes stratify.part-lines'

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `metric` |
| Fix | none — where the module splits, and which part is the entity, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/tools/price.py"
    class PriceTool: ...
    ```

    **Case 2**
    ```python title="src/pkg/engines/cache.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/logic/tools/quote/price/tool.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```

    **Case 2**
    ```python title="src/pkg/logic/infra/harness/harness.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```

    **Case 3**
    ```python title="src/pkg/api/router/chat.py"
    x0 = 1
    x1 = 1
    x2 = 1
    x3 = 1
    x4 = 1
    x5 = 1
    x6 = 1
    x7 = 1
    x8 = 1
    x9 = 1
    x10 = 1
    x11 = 1
    x12 = 1
    x13 = 1
    x14 = 1
    x15 = 1
    x16 = 1
    x17 = 1
    x18 = 1
    x19 = 1
    x20 = 1
    x21 = 1
    x22 = 1
    x23 = 1
    x24 = 1
    x25 = 1
    x26 = 1
    x27 = 1
    x28 = 1
    x29 = 1
    x30 = 1
    x31 = 1
    x32 = 1
    x33 = 1
    x34 = 1
    x35 = 1
    x36 = 1
    x37 = 1
    x38 = 1
    x39 = 1
    x40 = 1
    x41 = 1
    x42 = 1
    x43 = 1
    x44 = 1
    x45 = 1
    x46 = 1
    x47 = 1
    x48 = 1
    x49 = 1
    x50 = 1
    x51 = 1
    x52 = 1
    x53 = 1
    x54 = 1
    x55 = 1
    x56 = 1
    x57 = 1
    x58 = 1
    x59 = 1
    x60 = 1
    x61 = 1
    x62 = 1
    x63 = 1
    x64 = 1
    x65 = 1
    x66 = 1
    x67 = 1
    x68 = 1
    x69 = 1
    x70 = 1
    x71 = 1
    x72 = 1
    x73 = 1
    x74 = 1
    x75 = 1
    x76 = 1
    x77 = 1
    x78 = 1
    x79 = 1
    x80 = 1
    x81 = 1
    x82 = 1
    x83 = 1
    x84 = 1
    x85 = 1
    x86 = 1
    x87 = 1
    x88 = 1
    x89 = 1
    x90 = 1
    x91 = 1
    x92 = 1
    x93 = 1
    x94 = 1
    x95 = 1
    x96 = 1
    x97 = 1
    x98 = 1
    x99 = 1
    x100 = 1
    x101 = 1
    x102 = 1
    x103 = 1
    x104 = 1
    x105 = 1
    x106 = 1
    x107 = 1
    x108 = 1
    x109 = 1
    x110 = 1
    x111 = 1
    x112 = 1
    x113 = 1
    x114 = 1
    x115 = 1
    x116 = 1
    x117 = 1
    x118 = 1
    x119 = 1
    x120 = 1
    x121 = 1
    x122 = 1
    x123 = 1
    x124 = 1
    x125 = 1
    x126 = 1
    x127 = 1
    x128 = 1
    x129 = 1
    x130 = 1
    x131 = 1
    x132 = 1
    x133 = 1
    x134 = 1
    x135 = 1
    x136 = 1
    x137 = 1
    x138 = 1
    x139 = 1
    x140 = 1
    x141 = 1
    x142 = 1
    x143 = 1
    x144 = 1
    x145 = 1
    x146 = 1
    x147 = 1
    x148 = 1
    x149 = 1
    x150 = 1
    x151 = 1
    x152 = 1
    x153 = 1
    x154 = 1
    x155 = 1
    x156 = 1
    x157 = 1
    x158 = 1
    x159 = 1
    x160 = 1
    x161 = 1
    x162 = 1
    x163 = 1
    x164 = 1
    x165 = 1
    x166 = 1
    x167 = 1
    x168 = 1
    x169 = 1
    x170 = 1
    x171 = 1
    x172 = 1
    x173 = 1
    x174 = 1
    x175 = 1
    x176 = 1
    x177 = 1
    x178 = 1
    x179 = 1
    x180 = 1
    x181 = 1
    x182 = 1
    x183 = 1
    x184 = 1
    x185 = 1
    x186 = 1
    x187 = 1
    x188 = 1
    x189 = 1
    x190 = 1
    x191 = 1
    x192 = 1
    x193 = 1
    x194 = 1
    x195 = 1
    x196 = 1
    x197 = 1
    x198 = 1
    x199 = 1
    x200 = 1
    x201 = 1
    x202 = 1
    x203 = 1
    x204 = 1
    x205 = 1
    x206 = 1
    x207 = 1
    x208 = 1
    x209 = 1
    x210 = 1
    x211 = 1
    x212 = 1
    x213 = 1
    x214 = 1
    x215 = 1
    x216 = 1
    x217 = 1
    x218 = 1
    x219 = 1
    x220 = 1
    x221 = 1
    x222 = 1
    x223 = 1
    x224 = 1
    x225 = 1
    x226 = 1
    x227 = 1
    x228 = 1
    x229 = 1
    x230 = 1
    x231 = 1
    x232 = 1
    x233 = 1
    x234 = 1
    x235 = 1
    x236 = 1
    x237 = 1
    x238 = 1
    x239 = 1
    x240 = 1
    x241 = 1
    x242 = 1
    x243 = 1
    x244 = 1
    x245 = 1
    x246 = 1
    x247 = 1
    x248 = 1
    x249 = 1
    x250 = 1
    x251 = 1
    x252 = 1
    x253 = 1
    x254 = 1
    x255 = 1
    x256 = 1
    x257 = 1
    x258 = 1
    x259 = 1
    x260 = 1
    x261 = 1
    x262 = 1
    x263 = 1
    x264 = 1
    x265 = 1
    x266 = 1
    x267 = 1
    x268 = 1
    x269 = 1
    x270 = 1
    x271 = 1
    x272 = 1
    x273 = 1
    x274 = 1
    x275 = 1
    x276 = 1
    x277 = 1
    x278 = 1
    x279 = 1
    x280 = 1
    x281 = 1
    x282 = 1
    x283 = 1
    x284 = 1
    x285 = 1
    x286 = 1
    x287 = 1
    x288 = 1
    x289 = 1
    x290 = 1
    x291 = 1
    x292 = 1
    x293 = 1
    x294 = 1
    x295 = 1
    x296 = 1
    x297 = 1
    x298 = 1
    x299 = 1
    x300 = 1
    x301 = 1
    x302 = 1
    x303 = 1
    x304 = 1
    x305 = 1
    x306 = 1
    x307 = 1
    x308 = 1
    x309 = 1
    x310 = 1
    x311 = 1
    x312 = 1
    x313 = 1
    x314 = 1
    x315 = 1
    x316 = 1
    x317 = 1
    x318 = 1
    x319 = 1
    x320 = 1
    x321 = 1
    x322 = 1
    x323 = 1
    x324 = 1
    x325 = 1
    x326 = 1
    x327 = 1
    x328 = 1
    x329 = 1
    x330 = 1
    x331 = 1
    x332 = 1
    x333 = 1
    x334 = 1
    x335 = 1
    x336 = 1
    x337 = 1
    x338 = 1
    x339 = 1
    x340 = 1
    x341 = 1
    x342 = 1
    x343 = 1
    x344 = 1
    x345 = 1
    x346 = 1
    x347 = 1
    x348 = 1
    x349 = 1
    x350 = 1
    x351 = 1
    x352 = 1
    x353 = 1
    x354 = 1
    x355 = 1
    x356 = 1
    x357 = 1
    x358 = 1
    x359 = 1
    x360 = 1
    x361 = 1
    x362 = 1
    x363 = 1
    x364 = 1
    x365 = 1
    x366 = 1
    x367 = 1
    x368 = 1
    x369 = 1
    x370 = 1
    x371 = 1
    x372 = 1
    x373 = 1
    x374 = 1
    x375 = 1
    x376 = 1
    x377 = 1
    x378 = 1
    x379 = 1
    x380 = 1
    x381 = 1
    x382 = 1
    x383 = 1
    x384 = 1
    x385 = 1
    x386 = 1
    x387 = 1
    x388 = 1
    x389 = 1
    x390 = 1
    x391 = 1
    x392 = 1
    x393 = 1
    x394 = 1
    x395 = 1
    x396 = 1
    x397 = 1
    x398 = 1
    x399 = 1
    x400 = 1
    x401 = 1
    x402 = 1
    x403 = 1
    x404 = 1
    x405 = 1
    x406 = 1
    x407 = 1
    x408 = 1
    x409 = 1
    x410 = 1
    x411 = 1
    x412 = 1
    x413 = 1
    x414 = 1
    x415 = 1
    x416 = 1
    x417 = 1
    x418 = 1
    x419 = 1
    x420 = 1
    x421 = 1
    x422 = 1
    x423 = 1
    x424 = 1
    x425 = 1
    x426 = 1
    x427 = 1
    x428 = 1
    x429 = 1
    x430 = 1
    x431 = 1
    x432 = 1
    x433 = 1
    x434 = 1
    x435 = 1
    x436 = 1
    x437 = 1
    x438 = 1
    x439 = 1
    x440 = 1
    x441 = 1
    x442 = 1
    x443 = 1
    x444 = 1
    x445 = 1
    x446 = 1
    x447 = 1
    x448 = 1
    x449 = 1
    x450 = 1
    x451 = 1
    x452 = 1
    x453 = 1
    x454 = 1
    x455 = 1
    x456 = 1
    x457 = 1
    x458 = 1
    x459 = 1
    x460 = 1
    x461 = 1
    x462 = 1
    x463 = 1
    x464 = 1
    x465 = 1
    x466 = 1
    x467 = 1
    x468 = 1
    x469 = 1
    x470 = 1
    x471 = 1
    x472 = 1
    x473 = 1
    x474 = 1
    x475 = 1
    x476 = 1
    x477 = 1
    x478 = 1
    x479 = 1
    x480 = 1
    x481 = 1
    x482 = 1
    x483 = 1
    x484 = 1
    x485 = 1
    x486 = 1
    x487 = 1
    x488 = 1
    x489 = 1
    x490 = 1
    x491 = 1
    x492 = 1
    x493 = 1
    x494 = 1
    x495 = 1
    x496 = 1
    x497 = 1
    x498 = 1
    x499 = 1
    x500 = 1
    ```


### `stratify.one-unit`

a file of an entity's `models/` or `nodes/` folder holds one unit: one class a file (the project's flat `models/<x>.py` is natures.models-layer's, the contract `models/logic/**` stratify.contract-unit's)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | none — a split, not a move |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache/models/row.py"
    class Row: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadNode: ...
    ```

    **Case 3**
    ```python title="src/pkg/models/fleet.py"
    class Fleet: ...

    class Kind: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/cache/models/row.py"
    class Row: ...

    class Kind: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/nodes/read.py"
    class ReadNode: ...

    class WriteNode: ...
    ```


### `stratify.part-lines`

a part past its measure becomes a folder, one unit a file

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | none — a split, not a move |

=== "Passes"

    ```python title="src/pkg/engines/cache/models.py"
    class Row: ...
    ```

=== "Breaks"

    ```python title="src/pkg/processors/scan/nodes.py"
    y0 = 1
    y1 = 1
    y2 = 1
    y3 = 1
    y4 = 1
    y5 = 1
    y6 = 1
    y7 = 1
    y8 = 1
    y9 = 1
    y10 = 1
    y11 = 1
    y12 = 1
    y13 = 1
    y14 = 1
    y15 = 1
    y16 = 1
    y17 = 1
    y18 = 1
    y19 = 1
    y20 = 1
    y21 = 1
    y22 = 1
    y23 = 1
    y24 = 1
    y25 = 1
    y26 = 1
    y27 = 1
    y28 = 1
    y29 = 1
    y30 = 1
    y31 = 1
    y32 = 1
    y33 = 1
    y34 = 1
    y35 = 1
    y36 = 1
    y37 = 1
    y38 = 1
    y39 = 1
    y40 = 1
    y41 = 1
    y42 = 1
    y43 = 1
    y44 = 1
    y45 = 1
    y46 = 1
    y47 = 1
    y48 = 1
    y49 = 1
    y50 = 1
    y51 = 1
    y52 = 1
    y53 = 1
    y54 = 1
    y55 = 1
    y56 = 1
    y57 = 1
    y58 = 1
    y59 = 1
    y60 = 1
    y61 = 1
    y62 = 1
    y63 = 1
    y64 = 1
    y65 = 1
    y66 = 1
    y67 = 1
    y68 = 1
    y69 = 1
    y70 = 1
    y71 = 1
    y72 = 1
    y73 = 1
    y74 = 1
    y75 = 1
    y76 = 1
    y77 = 1
    y78 = 1
    y79 = 1
    y80 = 1
    y81 = 1
    y82 = 1
    y83 = 1
    y84 = 1
    y85 = 1
    y86 = 1
    y87 = 1
    y88 = 1
    y89 = 1
    y90 = 1
    y91 = 1
    y92 = 1
    y93 = 1
    y94 = 1
    y95 = 1
    y96 = 1
    y97 = 1
    y98 = 1
    y99 = 1
    y100 = 1
    y101 = 1
    y102 = 1
    y103 = 1
    y104 = 1
    y105 = 1
    y106 = 1
    y107 = 1
    y108 = 1
    y109 = 1
    y110 = 1
    y111 = 1
    y112 = 1
    y113 = 1
    y114 = 1
    y115 = 1
    y116 = 1
    y117 = 1
    y118 = 1
    y119 = 1
    y120 = 1
    y121 = 1
    y122 = 1
    y123 = 1
    y124 = 1
    y125 = 1
    y126 = 1
    y127 = 1
    y128 = 1
    y129 = 1
    y130 = 1
    y131 = 1
    y132 = 1
    y133 = 1
    y134 = 1
    y135 = 1
    y136 = 1
    y137 = 1
    y138 = 1
    y139 = 1
    y140 = 1
    y141 = 1
    y142 = 1
    y143 = 1
    y144 = 1
    y145 = 1
    y146 = 1
    y147 = 1
    y148 = 1
    y149 = 1
    y150 = 1
    y151 = 1
    y152 = 1
    y153 = 1
    y154 = 1
    y155 = 1
    y156 = 1
    y157 = 1
    y158 = 1
    y159 = 1
    y160 = 1
    y161 = 1
    y162 = 1
    y163 = 1
    y164 = 1
    y165 = 1
    y166 = 1
    y167 = 1
    y168 = 1
    y169 = 1
    y170 = 1
    y171 = 1
    y172 = 1
    y173 = 1
    y174 = 1
    y175 = 1
    y176 = 1
    y177 = 1
    y178 = 1
    y179 = 1
    y180 = 1
    y181 = 1
    y182 = 1
    y183 = 1
    y184 = 1
    y185 = 1
    y186 = 1
    y187 = 1
    y188 = 1
    y189 = 1
    y190 = 1
    y191 = 1
    y192 = 1
    y193 = 1
    y194 = 1
    y195 = 1
    y196 = 1
    y197 = 1
    y198 = 1
    y199 = 1
    y200 = 1
    y201 = 1
    y202 = 1
    y203 = 1
    y204 = 1
    y205 = 1
    y206 = 1
    y207 = 1
    y208 = 1
    y209 = 1
    y210 = 1
    y211 = 1
    y212 = 1
    y213 = 1
    y214 = 1
    y215 = 1
    y216 = 1
    y217 = 1
    y218 = 1
    y219 = 1
    y220 = 1
    y221 = 1
    y222 = 1
    y223 = 1
    y224 = 1
    y225 = 1
    y226 = 1
    y227 = 1
    y228 = 1
    y229 = 1
    y230 = 1
    y231 = 1
    y232 = 1
    y233 = 1
    y234 = 1
    y235 = 1
    y236 = 1
    y237 = 1
    y238 = 1
    y239 = 1
    y240 = 1
    y241 = 1
    y242 = 1
    y243 = 1
    y244 = 1
    y245 = 1
    y246 = 1
    y247 = 1
    y248 = 1
    y249 = 1
    y250 = 1
    y251 = 1
    y252 = 1
    y253 = 1
    y254 = 1
    y255 = 1
    y256 = 1
    y257 = 1
    y258 = 1
    y259 = 1
    y260 = 1
    y261 = 1
    y262 = 1
    y263 = 1
    y264 = 1
    y265 = 1
    y266 = 1
    y267 = 1
    y268 = 1
    y269 = 1
    y270 = 1
    y271 = 1
    y272 = 1
    y273 = 1
    y274 = 1
    y275 = 1
    y276 = 1
    y277 = 1
    y278 = 1
    y279 = 1
    y280 = 1
    y281 = 1
    y282 = 1
    y283 = 1
    y284 = 1
    y285 = 1
    y286 = 1
    y287 = 1
    y288 = 1
    y289 = 1
    y290 = 1
    y291 = 1
    y292 = 1
    y293 = 1
    y294 = 1
    y295 = 1
    y296 = 1
    y297 = 1
    y298 = 1
    y299 = 1
    y300 = 1
    y301 = 1
    y302 = 1
    y303 = 1
    y304 = 1
    y305 = 1
    y306 = 1
    y307 = 1
    y308 = 1
    y309 = 1
    y310 = 1
    y311 = 1
    y312 = 1
    y313 = 1
    y314 = 1
    y315 = 1
    y316 = 1
    y317 = 1
    y318 = 1
    y319 = 1
    y320 = 1
    y321 = 1
    y322 = 1
    y323 = 1
    y324 = 1
    y325 = 1
    y326 = 1
    y327 = 1
    y328 = 1
    y329 = 1
    y330 = 1
    y331 = 1
    y332 = 1
    y333 = 1
    y334 = 1
    y335 = 1
    y336 = 1
    y337 = 1
    y338 = 1
    y339 = 1
    y340 = 1
    y341 = 1
    y342 = 1
    y343 = 1
    y344 = 1
    y345 = 1
    y346 = 1
    y347 = 1
    y348 = 1
    y349 = 1
    y350 = 1
    y351 = 1
    y352 = 1
    y353 = 1
    y354 = 1
    y355 = 1
    y356 = 1
    y357 = 1
    y358 = 1
    y359 = 1
    y360 = 1
    y361 = 1
    y362 = 1
    y363 = 1
    y364 = 1
    y365 = 1
    y366 = 1
    y367 = 1
    y368 = 1
    y369 = 1
    y370 = 1
    y371 = 1
    y372 = 1
    y373 = 1
    y374 = 1
    y375 = 1
    y376 = 1
    y377 = 1
    y378 = 1
    y379 = 1
    y380 = 1
    y381 = 1
    y382 = 1
    y383 = 1
    y384 = 1
    y385 = 1
    y386 = 1
    y387 = 1
    y388 = 1
    y389 = 1
    y390 = 1
    y391 = 1
    y392 = 1
    y393 = 1
    y394 = 1
    y395 = 1
    y396 = 1
    y397 = 1
    y398 = 1
    y399 = 1
    y400 = 1
    y401 = 1
    y402 = 1
    y403 = 1
    y404 = 1
    y405 = 1
    y406 = 1
    y407 = 1
    y408 = 1
    y409 = 1
    y410 = 1
    y411 = 1
    y412 = 1
    y413 = 1
    y414 = 1
    y415 = 1
    y416 = 1
    y417 = 1
    y418 = 1
    y419 = 1
    y420 = 1
    y421 = 1
    y422 = 1
    y423 = 1
    y424 = 1
    y425 = 1
    y426 = 1
    y427 = 1
    y428 = 1
    y429 = 1
    y430 = 1
    y431 = 1
    y432 = 1
    y433 = 1
    y434 = 1
    y435 = 1
    y436 = 1
    y437 = 1
    y438 = 1
    y439 = 1
    y440 = 1
    y441 = 1
    y442 = 1
    y443 = 1
    y444 = 1
    y445 = 1
    y446 = 1
    y447 = 1
    y448 = 1
    y449 = 1
    y450 = 1
    y451 = 1
    y452 = 1
    y453 = 1
    y454 = 1
    y455 = 1
    y456 = 1
    y457 = 1
    y458 = 1
    y459 = 1
    y460 = 1
    y461 = 1
    y462 = 1
    y463 = 1
    y464 = 1
    y465 = 1
    y466 = 1
    y467 = 1
    y468 = 1
    y469 = 1
    y470 = 1
    y471 = 1
    y472 = 1
    y473 = 1
    y474 = 1
    y475 = 1
    y476 = 1
    y477 = 1
    y478 = 1
    y479 = 1
    y480 = 1
    y481 = 1
    y482 = 1
    y483 = 1
    y484 = 1
    y485 = 1
    y486 = 1
    y487 = 1
    y488 = 1
    y489 = 1
    y490 = 1
    y491 = 1
    y492 = 1
    y493 = 1
    y494 = 1
    y495 = 1
    y496 = 1
    y497 = 1
    y498 = 1
    y499 = 1
    y500 = 1
    ```


### `stratify.part-units`

a part past its measure becomes a folder, one unit a file

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `metric` |
| Fix | none — a split, not a move |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/cache/models.py"
    class Row0: ...
    class Row1: ...
    class Row2: ...
    class Row3: ...
    class Row4: ...
    class Row5: ...
    class Row6: ...
    class Row7: ...
    class Row8: ...
    class Row9: ...
    class Row10: ...
    class Row11: ...
    class Row12: ...
    class Row13: ...
    class Row14: ...
    class Row15: ...
    ```

    **Case 2**
    ```python title="src/pkg/processors/scan/nodes.py"
    class ReadNode: ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/cache/models.py"
    class Row0: ...
    class Row1: ...
    class Row2: ...
    class Row3: ...
    class Row4: ...
    class Row5: ...
    class Row6: ...
    class Row7: ...
    class Row8: ...
    class Row9: ...
    class Row10: ...
    class Row11: ...
    class Row12: ...
    class Row13: ...
    class Row14: ...
    class Row15: ...
    class Row16: ...
    ```


### `stratify.thin-kind`

a folder is earned by what it holds, never by the wish to group: an entity with its companions, or a kind that groups entities; a folder of logic/ whose modules only declare — type aliases, models, enums, literals, no function, no class with a method of its own beyond the dunders, no class descending from the category's base.py — is a companion dressed as a folder, folded into the parent's models.py or bank.py; a category with one entity is OST, not a thin kind

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — models.py or bank.py is the author's call, by what the modules declare |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.base import Card


    class AcceptCard(Card): ...
    ```

    ```python title="src/pkg/logic/cards/base.py"
    from pydantic import BaseModel


    class Card(BaseModel): ...
    ```

    ```python title="src/pkg/logic/cards/models.py"
    from pydantic import BaseModel


    class PricePiece(BaseModel): ...
    ```

    ```python title="src/pkg/logic/cards/prices/card.py"
    from pkg.logic.cards.base import Card


    class PricesCard(Card): ...
    ```

    ```python title="src/pkg/logic/cards/prices/models.py"
    from pydantic import BaseModel


    class PricesItem(BaseModel): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/domains/base.py"
    from pydantic import BaseModel


    class Domain(BaseModel): ...
    ```

    ```python title="src/pkg/logic/domains/car/prequote.py"
    from pkg.logic.domains.shared.prequote import PersonPrequote


    class CarPrequote(PersonPrequote): ...
    ```

    ```python title="src/pkg/logic/domains/car/quote.py"
    from pkg.logic.domains.car.prequote import CarPrequote


    class CarQuote(CarPrequote): ...
    ```

    ```python title="src/pkg/logic/domains/shared/prequote.py"
    from pkg.logic.domains.base import Domain


    class PersonPrequote(Domain): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/context/aivo.py"
    from pydantic import BaseModel


    class AivoContext(BaseModel): ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/forms/scan/base.py"
    class Form: ...
    ```

    ```python title="src/pkg/logic/forms/scan/plate.py"
    from pkg.logic.forms.scan.base import Form


    class PlateForm(Form): ...
    ```

    **Case 5**
    ```python title="src/pkg/logic/tools/find/web.py"
    async def find() -> None: ...
    ```

=== "Breaks"

    ```python title="src/pkg/logic/cards/accept.py"
    from pkg.logic.cards.base import Card


    class AcceptCard(Card): ...
    ```

    ```python title="src/pkg/logic/cards/base.py"
    from pydantic import BaseModel


    class Card(BaseModel): ...
    ```

    ```python title="src/pkg/logic/cards/pieces/amount.py"
    from typing import Annotated

    from pydantic import Field

    type AmountPiece = Annotated[float, Field(ge=0)]
    ```

    ```python title="src/pkg/logic/cards/pieces/price.py"
    from pydantic import BaseModel


    class PricePiece(BaseModel):
        amount: float

        def __str__(self) -> str: ...
    ```

