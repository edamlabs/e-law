# BANKS

The `eager` rules whose own set is BANKS.

### `banks.env-clustered`

a dotenv file is the settings tree: each section is `##### CLUSTER #####`, the settings cluster that declares its keys (the file's stem under `config/`, in capitals), or `##### NAME (foreign) #####`; a key sits under the cluster that declares it; no line is anything but the file's first comment, a section, a key (commented or not) or blank — a key's documentation is its setting's description

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `dotenv` |
| Fix | none — moving a key or a line between sections is a reading of what declares it, and a removed comment may hold what its setting's description lacks |

=== "Passes"

    **Case 1**
    ```python title=".env.example"
    # pkg — copy to .env

    ##### INFRA #####
    APP_ENV=dev

    ##### PROVIDERS #####
    # DB_URL=postgres://x

    ##### STACK (foreign) #####
    POSTGRES_PASSWORD=x
    ```

    ```python title="src/pkg/infra/config/infra.py"
    class InfraSettings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    ```python title="src/pkg/infra/config/providers.py"
    class ProvidersSettings(BaseSettings):
        DB_URL: str = 'x'
    ```

    **Case 2**
    ```python title=".env"
    ##### LOGIC #####
    RECALL_TTL=2
    ```

    ```python title="src/pkg/infra/config/logic/memory.py"
    class MemorySettings(BaseSettings):
        RECALL_TTL: int = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title=".env.example"
    ##### INFRA #####
    APP_ENV=dev
    DB_URL=x
    ```

    ```python title="src/pkg/infra/config/infra.py"
    class InfraSettings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    ```python title="src/pkg/infra/config/providers.py"
    class ProvidersSettings(BaseSettings):
        DB_URL: str = 'x'
    ```

    **Case 2**
    ```python title=".env.example"
    ##### INFRA #####
    ### APP — local | test | prod
    APP_ENV=dev
    ```

    ```python title="src/pkg/infra/config/infra.py"
    class InfraSettings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    **Case 3**
    ```python title=".env.example"
    ##### APP — where it listens #####
    APP_ENV=dev
    ```

    ```python title="src/pkg/infra/config/infra.py"
    class InfraSettings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    **Case 4**
    ```python title=".env.example"
    # first
    # second comment
    ##### INFRA #####
    APP_ENV=dev
    ```

    ```python title="src/pkg/infra/config/infra.py"
    class InfraSettings(BaseSettings):
        APP_ENV: str = 'dev'
    ```


### `banks.env-declared`

a dotenv key names a declared setting and sits under a `##### NAME #####` section; what something else reads sits under a `(foreign)` one

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `dotenv` |
| Fix | none — a key that names no setting is a typo or a setting renamed, and only its author knows which; either way the application runs without the value |

=== "Passes"

    **Case 1**
    ```python title=".env.example"
    ##### APP #####
    ### prose is no key=
    APP_ENV=dev
    #DECISION_MODEL_API_KEY=
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        APP_ENV: str = 'dev'
        DECISION_MODEL_API_KEY: str | None = None
    ```

    **Case 2**
    ```python title=".env.example"
    ##### DB #####
    DB_HOST=x
    SECRET_TOKEN=y
    ```

    ```python title="src/pkg/infra/config/db.py"
    class DbSettings(BaseSettings):
        model_config = SettingsConfigDict(env_prefix='DB_')
        HOST: str = 'x'
        TOKEN: str = Field('t', validation_alias='SECRET_TOKEN')
    ```

    **Case 3**
    ```python title=".env.example"
    ##### APP #####
    APP_ENV=dev
    ##### MARVIN TEST (foreign) #####
    POSTGRES_PASSWORD=x
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    **Case 4**
    ```python title=".env.example"
    ANYTHING=1
    ```

    ```python title="src/pkg/infra/config/tier.py"
    class Tier(BaseModel):
        NAME: str
    ```

=== "Breaks"

    **Case 1**
    ```python title=".env.example"
    ##### APP #####
    #DECISION_API_KEY=
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        DECISION_MODEL_API_KEY: str | None = None
    ```

    **Case 2**
    ```python title=".env.example"
    APP_ENV=dev
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    **Case 3**
    ```python title=".env.example"
    ##### APP #####
    APP_ENV=dev
    ##### MARVIN TEST (foreign) #####
    POSTGRES_PASSWORD=x
    ##### BACK #####
    OTHER=1
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        APP_ENV: str = 'dev'
    ```

    **Case 4**
    ```python title=".env"
    ##### APP #####
    APP_ENVV=dev
    ```

    ```python title="src/pkg/infra/settings.py"
    class Settings(BaseSettings):
        APP_ENV: str = 'dev'
    ```


### `banks.event-not-fstring`

a log event is a name and its fields, never an f-string

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff 0.17.6 preview rewrites f"hello {name}" to "hello %s", name: a %-argument, never the event and its fields (name=name); which words are the event and which are the fields is the author's naming |

=== "Passes"

    ```python
    import logging

    logger = logging.getLogger(__name__)


    def run(name: str) -> None:
        logger.info('hello', extra={'name': name})
    ```

=== "Breaks"

    ```python
    import logging

    logger = logging.getLogger(__name__)


    def run(name: str) -> None:
        logger.info(f'hello {name}')
    ```


### `banks.file-parents`

never a path read from below: a location is absolute and given (the environment, a setting, the event) or anchored once at the root (`Path(sys.prefix).parent`), never derived from the module's own file

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — where the location comes from — a setting, the environment, the root anchor — is the author's to give |

=== "Passes"

    **Case 1**
    ```python
    ROOT: Final = Path(sys.prefix).parent
    ```

    **Case 2**
    ```python
    here = Path(os.environ['CLAUDE_PROJECT_DIR'])
    ```

=== "Breaks"

    **Case 1**
    ```python
    ROOT = Path(__file__).resolve().parents[2]
    ```

    **Case 2**
    ```python
    HERE = Path(__file__).parent / 'data'
    ```

    **Case 3**
    ```python
    x = pathlib.Path(__file__).parents[1]
    ```


### `banks.literalstring-cast`

a cast to LiteralString defeats the statement bank: allowed once, where a statement arrives as data: register an exception

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the text being cast is data, and only a bank member or a marked exception can stand in for it |

=== "Passes"

    ```python
    sql = Query(text, 'migration')
    ```

=== "Breaks"

    **Case 1**
    ```python
    sql = cast(LiteralString, text)
    ```

    **Case 2**
    ```python
    sql = typing.cast(LiteralString, text)
    ```


### `banks.logger-singleton`

one logger: import `logger` from infra/logger; a structlog logger built at a call site escapes the singleton (its setup, its redact stage, its tracer hook)

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a named logger may carry bound context, and the singleton's import path is the project's own |

=== "Passes"

    **Case 1**
    ```python
    logger.info("graph.built")
    ```

    **Case 2**
    ```python title="src/pkg/systems/kanon/infra/logger.py"
    import structlog

    logger = structlog.get_logger('kanon')
    ```

=== "Breaks"

    **Case 1**
    ```python
    structlog.get_logger("app").info("graph.built")
    ```

    **Case 2**
    ```python
    get_logger().warning('x')
    ```


### `banks.no-hand-prompt`

a model is never called with a hand-written prompt: it comes from the harness, through a PromptSpec

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the prompt moves to a harness file and a PromptSpec the author writes |

=== "Passes"

    ```python
    state = await graph.ainvoke({'messages': messages}, config)
    ```

=== "Breaks"

    **Case 1**
    ```python
    label = await self._classifier.classify(INSTRUCTION, text, labels, config)
    ```

    **Case 2**
    ```python
    reply = await model.ainvoke('Say hello to the customer', config)
    ```


### `banks.no-inline-key`

a key's format belongs to the type it identifies: a method of it, `Kind.REFUSAL.key(turn)`, never an f-string assembled where the key is used

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — which type the key identifies, and so which type gains the method, is the author's to name |

=== "Passes"

    **Case 1**
    ```python
    key = Kind.REFUSAL.key(turn)
    ```

    **Case 2**
    ```python
    label = f'{prefix}-{turn}'
    ```

    **Case 3**
    ```python
    key = prefix
    ```

    **Case 4**
    ```python
    key = f'{prefix}'
    ```

    **Case 5**
    ```python
    cache.get(key=Kind.REFUSAL.key(turn))
    ```

=== "Breaks"

    **Case 1**
    ```python
    key = f'{prefix}-{turn}'
    ```

    **Case 2**
    ```python
    idempotency_key = f'refusal:{thread}:{turn}'
    ```

    **Case 3**
    ```python
    self.cache_key: str = f'{self.name}/{path}'
    ```

    **Case 4**
    ```python
    cache.get(key=f'user:{user_id}')
    ```


### `banks.no-inline-sql`

SQL or SPARQL outside its bank: a statement is a member of the consumer's statement enum (query.py), with its description and parameter types

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the member's name, description and parameter types are written by hand, and an f-string has to become parameters |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/catalog/bank.py"
    class CatalogStatement(StrEnum):
        EDITIONS = "SELECT id FROM editions WHERE active"
    ```

    **Case 2**
    ```python
    label = 'select a plan'
    ```

    **Case 3**
    ```python
    x = 'SELECT is a keyword'
    ```

=== "Breaks"

    **Case 1**
    ```python
    q = 'SELECT 1'
    ```

    **Case 2**
    ```python
    q = 'PREFIX ex: <http://example.org/> SELECT ?s WHERE { ?s ex:p ?o }'
    ```

    **Case 3**
    ```python
    q = 'CONSTRUCT { ?s ?p ?o } WHERE { ?s ?p ?o }'
    ```

    **Case 4**
    ```python
    q = (
        'ASK { ?s ?p ?o '
        '}'
    )
    ```

    **Case 5**
    ```python
    q = f'DELETE FROM t WHERE id = {i}'
    ```

    **Case 6**
    ```python
    q = (
        'SELECT a '
        'FROM t'
    )
    ```


### `banks.no-os-environ`

config is read once, at the composition root, through pydantic-settings: never `os.environ` or `os.getenv`

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the setting that replaces the environment read, and where it is declared, is the author's |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/infra/config.py"
    import os

    home = os.path.expanduser('~')
    ```

    **Case 2**
    ```python title="src/pkg/runtime/deps.py"
    import os

    provider = HouseProvider(os.environ)
    agent = Agent(environ=os.environ)
    shell = Shell({**os.environ, 'A': '1'})
    ```

    **Case 3**
    ```python title="src/pkg/adapters/workspace.py"
    import asyncio
    import os

    async def run():
        return await asyncio.create_subprocess_exec('git', env=os.environ | {'GIT_TERMINAL_PROMPT': '0'})
    ```

    **Case 4**
    ```python title="src/pkg/adapters/workspace.py"
    import os

    env = {'A': '1'} | os.environ
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/routes.py"
    import os

    home = os.environ['HOME']
    ```

    **Case 2**
    ```python title="src/pkg/api/routes.py"
    import os

    home = os.getenv('HOME')
    ```

    **Case 3**
    ```python title="src/pkg/api/routes.py"
    import os

    search = os.environ.get('PATH', '')
    ```

    **Case 4**
    ```python title="src/pkg/api/routes.py"
    from os import environ
    ```


### `banks.no-print`

never `print`: a structured log event

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    ```python
    logger.info('ready')
    ```

=== "Breaks"

    ```python
    print('ready')
    ```

=== "Fixed — before"

    ```python
    print('ready')
    size = 1
    ```

=== "Fixed — after"

    ```python
    size = 1
    ```


### `banks.no-prose-literal`

a prompt or prose written in code: it lives in a versioned bank (an agent file, a text table per language)

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the bank, its language key and its version are the project's to choose |

=== "Passes"

    **Case 1**
    ```python
    LABEL = 'a short line'
    ```

    **Case 2**
    ```python
    EVIDENCE = 'PREFIX ex: <http://example.org/> SELECT ?s ?p ?o WHERE { ?s ?p ?o . ?s ex:kind ex:Thing . ?s ex:name ?n . ?s ex:made ?m . ?m ex:by ?b . ?b ex:name ?bn . ?s ex:part ?q . ?q ex:name ?qn . ?q ex:kind ex:Part . ?q ex:of ?s . ?s ex:seen ?w . ?w ex:at ?t . }'
    ```

    **Case 3**
    ```python
    TOUCHED = (
        'CONSTRUCT { ?s ?p ?o } WHERE { ?s ?p ?o . ?s ex:kind ex:Thing . ?s ex:name ?n . ?s ex:made ?m . ?m ex:by ?b . '
        '?b ex:name ?bn . ?s ex:part ?q . ?q ex:name ?qn . ?q ex:kind ex:Part . ?q ex:of ?s . ?s ex:seen ?w . ?w ex:at ?t . }'
    )
    ```

    **Case 4**
    ```python
    class Query(Base, Enum):
        PROMPT = 'word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word'
    ```

    **Case 5**
    ```python
    ARGV = ('env', '-i', 'a=b', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word', 'word')
    ```

    **Case 6**
    ```python
    TABLE = '| Lens | Findings | Candidates | Proposals | Causes | Open | a | b | c | d | e | f | g | h | i | j | k | l | m | n | o | p | q | r | s | t | u | v | w | x | y | z | a | b | c | d | e | f | g | h | i |'
    ```

=== "Breaks"

    **Case 1**
    ```python
    PROMPT = 'it\'s the door\'s word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word'
    ```

    **Case 2**
    ```python
    PROMPT = "the API's door says 'hello' word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word"
    ```

    **Case 3**
    ```python
    PROMPT = 'word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word word'
    ```

    **Case 4**
    ```python
    PROMPT = (
        'word word word word word word word word word word word word word word word word word word word '
        'word word word word word word word word word word word word word word word word word word word word word word '
    )
    ```


### `banks.no-prose-pattern`

a pattern over human language inline: it is a member of a rule bank keyed by (label, language), with its description, hits and misses

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the bank member needs its label, language, hits and misses, which the pattern does not carry |

=== "Passes"

    **Case 1**
    ```python
    SLOT = re.compile(r'\{(\w+)\}')
    ```

    **Case 2**
    ```python
    PROJECTION = re.compile(r'\bSELECT\s+(?:DISTINCT\s+|REDUCED\s+)?(.*?)(?:\bWHERE\b|\{)', re.IGNORECASE | re.DOTALL)
    ```

    **Case 3**
    ```python
    SKIP = re.compile(r'(?:^|/)(?:tests?/resources|fixtures?|vendor)|node_modules|site-packages')
    ```

=== "Breaks"

    **Case 1**
    ```python
    HELLO = re.compile(r'hola|buenas|saludos', re.I)
    ```

    **Case 2**
    ```python
    found = re.search(r'\bseguro\s+de\s+vida|salud|decesos', text)
    ```

    **Case 3**
    ```python
    ABSOLUTE = re.compile(r'\b(MUST|NEVER|ALWAYS|FORBIDDEN)\b')
    ```


### `banks.no-regex-in-logic`

no regular expressions in the logic: a format's live in ops/, an intent's live nowhere — a model reads intent

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — whether the expression reads a format or an intent decides if it moves to ops/ or is replaced by a model |

=== "Passes"

    ```python
    import msgspec
    ```

=== "Breaks"

    **Case 1**
    ```python
    import re
    ```

    **Case 2**
    ```python
    from re import compile
    ```


### `banks.no-stdlib-logging`

one logger: `logger` of infra/logger, structlog's; never the standard library's `logging`

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the event name and its fields replace the message string, and only the author knows them |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/routes.py"
    from pkg.infra.logger import logger

    logger.info('route.served')
    ```

    **Case 2**
    ```python title="src/pkg/infra/logger.py"
    import logging

    root = logging.getLogger()
    ```

    **Case 3**
    ```python title="src/pkg/runtime/lifespan.py"
    import logging

    level = logging.INFO
    name = logging.getLevelName(level)
    ```

    **Case 4**
    ```python title="src/pkg/runtime/lifespan.py"
    from logging import INFO
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/routes.py"
    import logging

    log = logging.getLogger(__name__)
    ```

    **Case 2**
    ```python title="src/pkg/api/routes.py"
    import logging

    logging.basicConfig(level=logging.INFO)
    ```

    **Case 3**
    ```python title="src/pkg/api/routes.py"
    import logging

    sink = logging.StreamHandler()
    ```

    **Case 4**
    ```python title="src/pkg/api/routes.py"
    import logging.handlers
    ```

    **Case 5**
    ```python title="src/pkg/api/routes.py"
    from logging import getLogger
    ```


### `banks.no-text-in-code`

no text a model reads or a person hears lives in Python: it is a member of a semantic bank, keyed by language and versioned

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the harness file, its key and its loader are the author's to name |

=== "Passes"

    **Case 1**
    ```python
    def f():
        """A docstring may say as much as it needs. It is documentation."""
    ```

    **Case 2**
    ```python
    label = 'on_topic'
    ```

    **Case 3**
    ```python title="src/pkg/models/bank/query.py"
    SELECT_ALL = 'SELECT id, name, email, created_at FROM users WHERE active = true AND deleted_at IS NULL ORDER BY name ASC LIMIT 100 OFFSET 0'
    ```

=== "Breaks"

    **Case 1**
    ```python
    INSTRUCTION = 'Classify the message. Answer with the label only.'
    ```

    **Case 2**
    ```python
    msg = f'`{tool}` is not available now: {why}. Do not call it again in this turn.'
    ```


### `banks.port-takes-bank-type`

a need port that admits a raw string for a statement or a command: it takes the bank's member type (a capability port of ports/ carries the generic `query: str`)

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the bank type may not exist yet, and every provider and caller of the port changes with the signature |

=== "Passes"

    **Case 1**
    ```python
    class DatabasePort(Protocol):
        async def fetch(self, query: Query) -> list[Row]: ...
    ```

    **Case 2**
    ```python
    class Client:
        def run(self, sql: str) -> None: ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/database.py"
    class DatabasePort(Protocol):
        async def fetch(self, query: str) -> list[Row]: ...
    ```

=== "Breaks"

    ```python
    class DatabasePort(Protocol):
        async def fetch(self, sql: str) -> list[Row]: ...
    ```


### `banks.settings-case`

a setting is named as its environment variable: in CAPITALS

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — renaming a setting renames its environment variable, and every deployment that sets it |

=== "Passes"

    **Case 1**
    ```python
    class S(BaseSettings):
        APP_ENV: str = 'dev'
        model_config = SettingsConfigDict()
    ```

    **Case 2**
    ```python
    class AgentTier(BaseModel):
        api_base: str | None = None
    ```

=== "Breaks"

    **Case 1**
    ```python
    class S(BaseSettings):
        app_env: str = 'dev'
    ```

    **Case 2**
    ```python
    class SecretsEnv(SettingsBase):
        app_env: str = 'dev'
    ```


### `banks.settings-root-only`

settings are read by the doors and the composition root alone (api/, cli, __main__, main, runtime/, lifespan); below them a value is handed down, typed

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the value has to be threaded from the root through every constructor down to the reader |

=== "Passes"

    **Case 1**
    ```python
    from pkg.infra.config.base import Env
    ```

    **Case 2**
    ```python
    from pkg.infra.state import InfraState
    ```

    **Case 3**
    ```python title="src/pkg/cli.py"
    from pkg.infra.settings import settings as st
    ```

    **Case 4**
    ```python title="src/pkg/__main__.py"
    from pkg.infra.settings import settings as st
    ```

    **Case 5**
    ```python title="src/pkg/harness/runtime/deps.py"
    from pkg.infra.settings import settings as st
    ```

    **Case 6**
    ```python title="src/pkg/harness/runtime/lifespan.py"
    from pkg.infra.settings import settings as st
    ```

=== "Breaks"

    **Case 1**
    ```python
    from pkg.infra.settings import settings as st
    ```

    **Case 2**
    ```python
    from pkg.infra import settings
    ```

    **Case 3**
    ```python
    import pkg.infra.settings
    ```


### `banks.use-library-constant`

a library's word is imported, never spelled: a status code is `http.HTTPStatus.NOT_FOUND` or the framework's own status constant, and LangGraph's `__start__` and `__end__` are `START` and `END`

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which name of the library's enum a code stands for, and the import it needs, are the author's to pick |

=== "Passes"

    **Case 1**
    ```python
    raise HTTPException(status_code=HTTPStatus.NOT_FOUND)
    ```

    **Case 2**
    ```python
    if response.status_code == HTTPStatus.OK:
        pass
    ```

    **Case 3**
    ```python
    retries = 404
    ```

    **Case 4**
    ```python
    builder.add_edge(START, 'plan')
    ```

    **Case 5**
    ```python
    label = '__init__'
    ```

=== "Breaks"

    **Case 1**
    ```python
    raise HTTPException(status_code=404)
    ```

    **Case 2**
    ```python
    if response.status_code == 200:
        pass
    ```

    **Case 3**
    ```python
    @router.post('/runs', status_code=201)
    def create() -> None: ...
    ```

    **Case 4**
    ```python
    builder.add_edge('__start__', 'plan')
    ```

    **Case 5**
    ```python
    builder.add_edge('plan', "__end__")
    ```


### `natures.infra-config`

`infra/config/` holds the settings clusters: one per layer that has knobs (`base`, `providers`, `logic`, `infra`…), and any other cluster named by the subject it configures (`theme`, `agent`) once the project declares it in `[tool.law.profiles.config] categories`; an undeclared cluster is a piece of configuration nobody can find

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which layer a cluster's knobs serve is the author's to say |

=== "Passes"

    ```python title="src/pkg/infra/config/base.py"
    class BaseConfig: ...
    ```

    ```python title="src/pkg/infra/config/providers.py"
    class ProvidersConfig: ...
    ```

=== "Breaks"

    ```python title="src/pkg/infra/config/database.py"
    class DatabaseConfig: ...
    ```

