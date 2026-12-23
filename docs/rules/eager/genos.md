# GENOS

The `eager` rules whose own set is GENOS.

### `natures.adapter-category`

the folders directly under `providers/adapters/` are the house's provider categories (store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer; the second level is the capability), never discovered: a business category is the project's own, added in `[tool.law.profiles.adapter] categories = [...]` in pyproject.toml (`[profiles.adapter]` in law.toml) before its folder appears; the declared list extends the default

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the category is real and joins the declaration, or the adapter belongs under one already declared, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/adapters/file/redis.py"
    class RedisAdapter: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/adapters/watch/kafka.py"
    class KafkaAdapter: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/document/redis.py"
    class RedisAdapter: ...
    ```


### `natures.driver-category`

the folders directly under `providers/drivers/` are the house's provider categories (store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer; the second level is the capability), never discovered: a business category (an `insurer`) is the project's own, added in `[tool.law.profiles.driver] categories = [...]` in pyproject.toml (`[profiles.driver]` in law.toml) before its folder appears; the declared list extends the default

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether the category is real and joins the declaration, or the driver belongs under one already declared, is the author's to say |

=== "Passes"

    ```python title="src/pkg/providers/drivers/insurer/azs.py"
    class AzsDriver: ...
    ```

    ```python title="src/pkg/providers/drivers/store/redis.py"
    class RedisDriver: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/service/web.py"
    class WebDriver: ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/document/ipid.py"
    class IpidDriver: ...
    ```


### `natures.mirror-adapters`

the mirror of a GENOS layer inherits its categories: under `api/lifespan/providers/adapters/`, a module or folder is a declared adapter category (store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer, and those the project adds), or the tree's `base` or `state`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, KATOPTRON, NATURES |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — whether the category is real and joins the declaration, or the module belongs under one already declared, is the author's to say |

=== "Passes"

    ```python title="src/pkg/api/lifespan/providers/adapters/file.py"
    def open_file(): ...
    ```

=== "Breaks"

    ```python title="src/pkg/api/lifespan/providers/adapters/watch.py"
    def open_watch(): ...
    ```


### `natures.mirror-drivers`

the mirror of a GENOS layer inherits its categories: under `api/lifespan/providers/drivers/`, a module or folder is a declared driver category (store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer, and those the project adds), or the tree's `base` or `state`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, KATOPTRON, NATURES |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — whether the category is real and joins the declaration, or the module belongs under one already declared, is the author's to say |

=== "Passes"

    ```python title="src/pkg/api/lifespan/providers/drivers/base.py"
    def open_drivers(): ...
    ```

    ```python title="src/pkg/api/lifespan/providers/drivers/insurer.py"
    def open_insurer(): ...
    ```

    ```python title="src/pkg/api/lifespan/providers/drivers/store.py"
    def open_store(): ...
    ```

=== "Breaks"

    ```python title="src/pkg/api/lifespan/providers/drivers/service.py"
    def open_web(): ...
    ```


### `natures.mirror-order`

`api/lifespan/providers/` mirrors concretions, where a provider's nature matters: it splits by the providers' own next level first — `base.py`, `drivers.py` or `drivers/`, `adapters.py` or `adapters/`, `state.py`, and `ports.py` (a Protocol always lives in a ports module) — and only then, under `drivers/` and `adapters/`, by the categories; `ports/` and `models/` are cut by category, for a port does not know which nature meets it

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, KATOPTRON, NATURES |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — which nature a category's module serves, and the split it takes, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/api/lifespan/providers/adapters.py"
    def open_adapters(): ...
    ```

    ```python title="src/pkg/api/lifespan/providers/base.py"
    class ProviderStack: ...
    ```

    ```python title="src/pkg/api/lifespan/providers/drivers.py"
    def open_drivers(): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/providers/store.py"
    class DatabasePort: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/api/lifespan/providers/store.py"
    def open_store(): ...
    ```

    **Case 2**
    ```python title="src/pkg/api/lifespan/providers/built.py"
    class Built: ...
    ```


### `natures.ports-category`

`ports/providers/` and `models/providers/` are cut straight by category (class 4.3): a port is the shape of the plug, named by capability, and does not know whether a driver or an adapter meets it — each entry is a declared driver or adapter category (store, model, speech, file, search, queue, observe, gate, notify, secret, compute, media, http, peer, and those the project adds), or the tree's `base` or `state`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, KATOPTRON, NATURES |
| Severity | `warning` |
| Engine | `tree` |
| Fix | none — whether the port folder is a real capability whose providers' category is missing from the declaration, or a stray folder, is the author's to say |

=== "Passes"

    ```python title="src/pkg/models/providers/state.py"
    class ProvidersState: ...
    ```

    ```python title="src/pkg/models/providers/store.py"
    class Row: ...
    ```

    ```python title="src/pkg/ports/providers/base.py"
    class ProviderPort: ...
    ```

    ```python title="src/pkg/ports/providers/file.py"
    class IpidPort: ...


    class DocPort: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ports/providers/service.py"
    class WebPort: ...
    ```

    **Case 2**
    ```python title="src/pkg/models/providers/drivers/store.py"
    class Row: ...
    ```


### `ost.ops-category`

a module or a folder of `ops/` names a category of the house's closed registry (algorithm, compose, crypto, file, hash, image, lexical, module, parser, pattern, registry, snap, tui, wrappers — e-arkhetypo common, docs/index.md): `ops/parser.py`, `ops/pattern/`, never `ops/net.py`, `ops/money.py` or `ops/text.py`; what a module holds joins the category it is, and a new category is a decision recorded in the registry first, then declared in `[tool.law.profiles.op] categories` (`[profiles.op]` in law.toml)

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which category a module's tools belong to, or whether they are agnostic at all, is read from what they do |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ops/parser.py"
    def parser_date(text: str) -> Date: ...
    ```

    ```python title="src/pkg/ops/pattern/money.py"
    def money_amount(text: str) -> Decimal: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/module.py"
    def module_find(package: str) -> list[str]: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ops/money.py"
    def money_amount(text: str) -> Decimal: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/text/fold.py"
    def fold_text(text: str) -> str: ...
    ```


### `ost.ops-class`

a class of `ops/<category>.py` carries its category as surname, in PascalCase: `ops/parser.py` holds `DateParser`, `ops/file.py` `<X>File`, `ops/snap.py` `GallerySnap`; a class of another category moves to that category's module

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `warning` |
| Engine | `shape` |
| Fix | none — renaming a class reaches every importer, and a class of another category moves module: the author's call |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ops/wrappers.py"
    class LatencyWrapper: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/parser.py"
    class DateParser: ...
    ```

    **Case 3**
    ```python title="src/pkg/ops/snap.py"
    class GallerySnap: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ops/file.py"
    class FileFinder: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/parser.py"
    class DateOperator: ...
    ```


### `ost.ops-class-nested`

a class of a stratified category, `ops/<category>/<name>.py`, still carries the category as surname: `ops/pattern/date.py` holds `DatePattern`, never `DateParser` nor `Date`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `warning` |
| Engine | `shape` |
| Fix | none — renaming a class reaches every importer, and a class of another category moves module: the author's call |

=== "Passes"

    ```python title="src/pkg/ops/pattern/date.py"
    class DatePattern: ...
    ```

=== "Breaks"

    ```python title="src/pkg/ops/pattern/date.py"
    class DateParser: ...
    ```


### `ost.ops-depth`

`ops/` stratifies once: a category folder, `ops/<category>/<what>.py`, holds one-word modules and no folder — a deeper tree is a second stratification, and the module that would carry it is a new category or a longer name

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — which module the deeper files fold into, or whether they are a category of their own, is the author's to say |

=== "Passes"

    ```python title="src/pkg/ops/pattern/date.py"
    def pattern_date(text: str) -> Date: ...
    ```

    ```python title="src/pkg/ops/pattern/text.py"
    def pattern_text(text: str) -> str: ...
    ```

=== "Breaks"

    ```python title="src/pkg/ops/pattern/sub/date.py"
    def pattern_sub_date(text: str) -> Date: ...
    ```


### `ost.ops-names`

a function of `ops/<category>.py` carries the category's own word as prefix, never its verb: `ops/lexical.py` holds `lexical_fold`, `ops/parser.py` `parser_date`, `ops/file.py` `file_scan`, never `fold`, `parse_date`; a function that belongs to another category moves to that category's module

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | none — the scope word after the category is the author's to choose, and a function of another category moves module |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ops/repo.py"
    def repo_clone(url: str) -> str: ...


    def _repo_sha(path: str) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/mask.py"
    def mask_text(text: str) -> str: ...


    def mask_card(card: str) -> str: ...
    ```

    **Case 3**
    ```python title="src/pkg/ops/date.py"
    def date_years(start: Date, end: Date) -> int: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ops/mask.py"
    def redact(text: str) -> str: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/mask.py"
    def mask(text: str) -> str: ...
    ```

    **Case 3**
    ```python title="src/pkg/ops/parser.py"
    def parse_date(text: str) -> Date: ...
    ```


### `ost.ops-names-nested`

a function of a stratified category, `ops/<category>/<what>.py`, carries the category then the module: `ops/pattern/date.py` holds `pattern_date`, `pattern_date_years`, never `date_years` nor `parse_date`

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | GENOS, OST |
| Severity | `error` |
| Engine | `shape` |
| Fix | none — the scope word after the module is the author's to choose, and a function of another category moves module |

=== "Passes"

    ```python title="src/pkg/ops/pattern/date.py"
    def pattern_date(text: str) -> Date: ...


    def pattern_date_years(start: Date, end: Date) -> int: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ops/pattern/date.py"
    def date_years(start: Date, end: Date) -> int: ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/pattern/date.py"
    def parse_date(text: str) -> Date: ...
    ```

