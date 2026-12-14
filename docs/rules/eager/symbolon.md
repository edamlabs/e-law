# SYMBOLON

The `eager` rules whose own set is SYMBOLON.

### `natures.dead-error`

an error nobody raises, catches or subclasses is dead: in an application, every class of `infra/errors.py` is named somewhere else in `src/` — a `raise`, an `except`, a subclass, an annotation — or it is removed; a library's errors are its consumers' to catch and are not judged (`category = "library"`, or no `main.py` at the package root)

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — removing a class is the author's to confirm: a consumer outside the project may catch it |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/engines/store.py"
    from pkg.infra.errors import StoreError


    def save() -> None:
        raise StoreError
    ```

    ```python title="src/pkg/infra/errors.py"
    class AppError(Exception): ...


    class StoreError(AppError): ...
    ```

    ```python title="src/pkg/main.py"
    x = 1
    ```

    **Case 2**
    ```python title="src/pkg/infra/errors.py"
    class LibraryError(Exception): ...
    ```

=== "Breaks"

    ```python title="src/pkg/engines/store.py"
    from pkg.infra.errors import StoreError


    def save() -> None:
        raise StoreError
    ```

    ```python title="src/pkg/infra/errors.py"
    class AppError(Exception): ...


    class StoreError(AppError): ...


    class GhostError(AppError): ...
    ```

    ```python title="src/pkg/main.py"
    x = 1
    ```


### `natures.errors-home`

every exception of the app lives in `infra/errors.py`, one `##### <ENTITY> #####` section per entity (core, providers, engines, logic): an error class defined anywhere else is scattered, and no one can see what the app may raise

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the class moves to infra/errors.py under its entity's section, and its importers follow |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/infra/errors.py"
    ##### PROVIDERS #####


    class SignerTimeoutError(TimeoutError): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/sign/driver.py"
    from pkg.infra.errors import SignerTimeoutError


    class SignDriver: ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/providers/drivers/sign/models.py"
    class SignerTimeoutError(TimeoutError): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/forms/errors.py"
    from pkg.infra.errors import AppError


    class FormError(AppError): ...
    ```


### `symbolon.annotated-argument`

everything typed: every argument is annotated

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the argument's type is the author's to name |

=== "Passes"

    ```python
    def run(value: int) -> None: ...
    ```

=== "Breaks"

    ```python
    def run(value) -> None: ...
    ```


### `symbolon.annotated-return`

everything typed: every public function's return is annotated

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff infers a return only from what it returns, and unsafely: the type is the author's to name |

=== "Passes"

    ```python
    def run(value: int) -> int:
        return value
    ```

=== "Breaks"

    ```python
    def run(value: int):
        return value
    ```


### `symbolon.chain-cause`

chain the cause: re-raise with `raise New(...) from error`

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: whether the cause is the error or none is the author's |

=== "Passes"

    ```python
    try:
        run()
    except ValueError as error:
        raise KeyError('k') from error
    ```

=== "Breaks"

    ```python
    try:
        run()
    except ValueError:
        raise KeyError('k')
    ```


### `symbolon.final-constant`

a module-level constant is Final

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    LIMIT: Final = 30
    ```

    **Case 2**
    ```python
    ELogger = beartype(ELogger)
    ```

    **Case 3**
    ```python
    MORNING, NIGHT = 6, 21
    ```

    **Case 4**
    ```python
    LIMIT: int
    ```

=== "Breaks"

    **Case 1**
    ```python
    PLACEHOLDER_KEY = 'EMPTY'
    ```

    **Case 2**
    ```python
    OPEN_TIMEOUT: float = 10.0
    ```

    **Case 3**
    ```python
    COLORS: Mapping[str, str] = MappingProxyType({})
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    X = 1
    ```

    **Case 2**
    ```python
    """Doc."""

    import os

    LIMIT: float = 10.0
    COLORS: Mapping[str, str] = MappingProxyType({
        'a': 'b',
    })
    OTHER = 'x'
    ```

    **Case 3**
    ```python
    from typing import Final

    X = 1
    ```

    **Case 4**
    ```python
    """Doc."""

    X = 1
    ```

    **Case 5**
    ```python
    from __future__ import annotations

    X = 1
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    from typing import Final

    X: Final = 1
    ```

    **Case 2**
    ```python
    """Doc."""

    import os
    from typing import Final

    LIMIT: Final[float] = 10.0
    COLORS: Final[Mapping[str, str]] = MappingProxyType({
        'a': 'b',
    })
    OTHER: Final = 'x'
    ```

    **Case 3**
    ```python
    from typing import Final

    X: Final = 1
    ```

    **Case 4**
    ```python
    """Doc."""

    from typing import Final

    X: Final = 1
    ```

    **Case 5**
    ```python
    from __future__ import annotations
    from typing import Final

    X: Final = 1
    ```


### `symbolon.isdecimal`

`str.isdigit()` accepts what `int()` refuses — superscripts and other digit marks (`'²'.isdigit()` is true, `int('²')` raises): a test that guards a number reads `isdecimal()`, the exact set `int()` parses

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | `unsafe` |

=== "Passes"

    ```python
    ok = text.isdecimal()
    ```

=== "Breaks"

    **Case 1**
    ```python
    month = int(text) if text.isdigit() else None
    ```

    **Case 2**
    ```python
    digits = [c for c in text if c.isdigit()]
    ```

=== "Fixed — before"

    ```python
    month = int(text) if text.isdigit() else None
    ```

=== "Fixed — after"

    ```python
    month = int(text) if text.isdecimal() else None
    ```


### `symbolon.models-protocol`

a Protocol lives in a ports module, never in `models.py`: `ports.py` of the package, or the project's `ports/` when shared; the models hold values, the ports hold the shapes a consumer asks of them

| | |
|---|---|
| Law | 9 · Expressive |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — the class moves to a ports module and its importers follow, and a value its signature names then needs a Protocol view of its own, which is the author's design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/ingest/models.py"
    from dataclasses import dataclass


    @dataclass
    class IngestRead:
        text: str
    ```

    **Case 2**
    ```python title="src/pkg/processors/ingest/models.py"
    class Protocol: ...


    class IngestFile(Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/processors/ingest/models.py"
    from pkg.ports.file import FilePort


    class IngestFile(FilePort): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/engines/agents/models.py"
    from typing import Protocol


    class SummaryFile(Protocol):
        text: str
    ```

    **Case 2**
    ```python title="src/pkg/engines/agents/models.py"
    import typing_extensions as te


    class SummaryFile(te.Protocol[int]): ...
    ```


### `symbolon.modern-syntax-optional`

modern syntax only: `X | None`, never `Optional`

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `safe` |

=== "Passes"

    ```python
    def run(value: int | None) -> None: ...
    ```

=== "Breaks"

    ```python
    from typing import Optional


    def run(value: Optional[int]) -> None: ...
    ```

=== "Fixed — before"

    ```python
    from typing import Optional


    def run(value: Optional[int]) -> None: ...
    ```

=== "Fixed — after"

    ```python
    from typing import Optional


    def run(value: int | None) -> None: ...
    ```


### `symbolon.modern-syntax-union`

modern syntax only: `X | Y`, never `Union`

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `safe` |

=== "Passes"

    ```python
    def run(value: int | str) -> None: ...
    ```

=== "Breaks"

    ```python
    from typing import Union


    def run(value: Union[int, str]) -> None: ...
    ```

=== "Fixed — before"

    ```python
    from typing import Union


    def run(value: Union[int, str]) -> None: ...
    ```

=== "Fixed — after"

    ```python
    from typing import Union


    def run(value: int | str) -> None: ...
    ```


### `symbolon.no-any-field`

Any hides the type: name it — ruff ANN401 holds a signature's top level, this rule a field, a variable and a type argument

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the real type is a fact about the data that the annotation does not hold |

=== "Passes"

    **Case 1**
    ```python
    def f(x: Any) -> Any: ...
    ```

    **Case 2**
    ```python
    def f(*args: Any, **kwargs: Any) -> None: ...
    ```

    **Case 3**
    ```python
    x: Mapping[str, Branch]
    ```

    **Case 4**
    ```python
    y = cast("Any", z)
    ```

=== "Breaks"

    **Case 1**
    ```python
    x: Any = None
    ```

    **Case 2**
    ```python
    class A:
        rule: dict[str, Any]
    ```

    **Case 3**
    ```python
    def f(x: Mapping[str, Any]) -> None: ...
    ```

    **Case 4**
    ```python
    def f() -> list[Any]: ...
    ```

    **Case 5**
    ```python
    type Row = Mapping[str, typing.Any]
    ```


### `symbolon.no-any-return`

no `Any` as a return: name the type, bind a type parameter or a Protocol — ruff's ANN401 holds it too, but a per-file ignore of the project's ruff configuration silences that one and this one answers only to an exception

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the real type is a fact about the data that the annotation does not hold |

=== "Passes"

    **Case 1**
    ```python
    def f(x: int) -> int: ...
    ```

    **Case 2**
    ```python
    def f(x: Any) -> None: ...
    ```

    **Case 3**
    ```python
    def f() -> list[Any]: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    def f() -> Any: ...
    ```

    **Case 2**
    ```python
    import typing


    class A:
        async def load(self) -> typing.Any: ...
    ```


### `symbolon.no-any-signature`

no `Any` atop a signature: name the type, bind a type parameter or a Protocol

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the type `Any` hides is the author's to name |

=== "Passes"

    ```python
    def run(value: int) -> None: ...
    ```

=== "Breaks"

    ```python
    from typing import Any


    def run(value: Any) -> None: ...
    ```


### `symbolon.no-bare-except-blind`

catch specific: `except Exception` only at a boundary, logged and re-raised

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: which exception fails here is the author's to name |

=== "Passes"

    ```python
    try:
        run()
    except ValueError:
        stop()
    ```

=== "Breaks"

    ```python
    try:
        run()
    except Exception:
        stop()
    ```


### `symbolon.no-bare-except-clause`

catch specific: never a bare `except:`

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: which exception fails here is the author's to name |

=== "Passes"

    ```python
    try:
        run()
    except ValueError:
        stop()
    ```

=== "Breaks"

    ```python
    try:
        run()
    except:
        stop()
    ```


### `symbolon.no-cast`

no cast: it tells the checker what is not proven — narrow, type the source or fix the stub; one that survives: register an exception

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — removing the cast turns a silenced claim into a checker error that only narrowing or a typed source resolves |

=== "Passes"

    **Case 1**
    ```python
    x = convert(value, T)
    ```

    **Case 2**
    ```python
    sql = cast(LiteralString, text)
    ```

=== "Breaks"

    **Case 1**
    ```python
    x = cast("Any", state)
    ```

    **Case 2**
    ```python
    x = typing.cast(int, y)
    ```

    **Case 3**
    ```python
    import typing as t

    x = t.cast('int', 1)
    ```


### `symbolon.no-empty-sentinel`

absence is a type, never a value: `X | None = None` when it may be absent, a non-empty type when it may not — never `""`

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — `X | None` or a required non-empty value is a choice, and every reader testing for `""` changes with it |

=== "Passes"

    **Case 1**
    ```python
    ask: Said | None = None
    ```

    **Case 2**
    ```python
    sep: str = " | "
    ```

    **Case 3**
    ```python
    x = ""
    ```

    **Case 4**
    ```python
    def f(a: str | None = None) -> None: ...
    ```

    **Case 5**
    ```python
    KEY: SecretStr | None = None
    ```

=== "Breaks"

    **Case 1**
    ```python
    ask: str = ""
    ```

    **Case 2**
    ```python
    code: str = ''
    ```

    **Case 3**
    ```python
    def f(a: str = "") -> None: ...
    ```

    **Case 4**
    ```python
    KEY: SecretStr = SecretStr("")
    ```


### `symbolon.no-finalizer`

no `__del__`: non-deterministic and not run at shutdown; a scope (`with`) owns the resource, `weakref.finalize` is the net

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the release moves into a context manager or a weakref.finalize that must not reference the object, a design the finalizer does not hold |

=== "Passes"

    **Case 1**
    ```python
    class Handle:
        def close(self) -> None: ...
    ```

    **Case 2**
    ```python
    class Handle:
        def __init__(self) -> None:
            self._fin = weakref.finalize(self, release)
    ```

    **Case 3**
    ```python
    def __del__() -> None: ...
    ```

=== "Breaks"

    ```python
    class Handle:
        def __del__(self) -> None:
            self.close()
    ```


### `symbolon.no-jump-finally`

`finally` never returns, breaks or continues: it swallows the exception in flight

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: what the jump meant to do has to move out of the cleanup |

=== "Passes"

    ```python
    def run() -> int:
        try:
            return 1
        finally:
            print('done')
    ```

=== "Breaks"

    ```python
    def run() -> int:
        try:
            return 1
        finally:
            return 2
    ```


### `symbolon.no-mutable-argument`

a function default is never mutable: `None` and the value built inside, or a frozen one

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — None-and-build or a frozen value is the author's choice, and the body that builds it is theirs |

=== "Passes"

    **Case 1**
    ```python
    def f(items: tuple[int, ...] = ()) -> None: ...
    ```

    **Case 2**
    ```python
    def f(items: list[int] | None = None) -> None: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    def f(items: list[int] = []) -> None: ...
    ```

    **Case 2**
    ```python
    class Box:
        def f(self, seen: dict[str, int] = {}) -> None: ...
    ```


### `symbolon.no-mutable-default`

a class attribute is never a mutable default: a frozen value, or a `ClassVar`

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: frozen or ClassVar is the author's choice |

=== "Passes"

    ```python
    class Box:
        items: tuple[int, ...] = ()
    ```

=== "Breaks"

    ```python
    class Box:
        items: list[int] = []
    ```


### `symbolon.no-object`

object is avoidable: a return or a field that hides the type — name it, bind a type parameter or a Protocol; where anything at all is the contract of a return or a field: register an exception (a parameter that takes anything is let through, and so is the implementation under `@overload` signatures: they are its contract)

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — a named type, a type parameter or a Protocol are three designs, and some places truly take anything |

=== "Passes"

    **Case 1**
    ```python
    def __eq__(self, other: object) -> bool: ...
    ```

    **Case 2**
    ```python
    async def __aexit__(self, *exc: object) -> None: ...
    ```

    **Case 3**
    ```python
    def f[T](x: T) -> T: ...
    ```

    **Case 4**
    ```python
    def f(x: object) -> None: ...
    ```

    **Case 5**
    ```python
    def f(state: Mapping[str, object], *args: object, flag: object = None) -> None: ...
    ```

    **Case 6**
    ```python
    @overload
    def f(x: int) -> Box[int]: ...
    @overload
    def f(x: str) -> Box[str]: ...
    def f(x: object) -> Box[object]: ...
    ```

    **Case 7**
    ```python
    class Walker:
        @typing.overload
        async def walk(self, x: int) -> Box[int]: ...

        async def walk(self, x: object) -> Box[object]: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    x: Mapping[str, object]
    ```

    **Case 2**
    ```python
    @overload
    def f(x: int) -> Box[int]: ...
    def f(x: object) -> Box[object]: ...

    def g() -> Box[object]: ...
    ```

    **Case 3**
    ```python
    def f() -> object: ...
    ```

    **Case 4**
    ```python
    def f(x: int) -> Mapping[str, object]: ...
    ```

    **Case 5**
    ```python
    class Box:
        held: object
    ```


### `symbolon.no-object-base`

no `object` among the bases: every class inherits from it already — name the base you mean or write none

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `safe` |

=== "Passes"

    **Case 1**
    ```python
    class Unit: ...
    ```

    **Case 2**
    ```python
    class Unit(Base): ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class Unit(object): ...
    ```

    **Case 2**
    ```python
    class Unit(object, Base): ...
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    class Unit(object): ...
    ```

    **Case 2**
    ```python
    class Unit(object, Base): ...
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    class Unit: ...
    ```

    **Case 2**
    ```python
    class Unit(Base): ...
    ```


### `symbolon.no-string-getattr`

an attribute is named by the code, not by a string: getattr, hasattr, setattr or delattr with a literal name is banned

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a default or a hasattr test means the attribute may be missing, which plain access would turn into a raise |

=== "Passes"

    **Case 1**
    ```python
    getattr(state, str(slot))
    ```

    **Case 2**
    ```python
    name = getattr(fn, '__name__', '')
    ```

    **Case 3**
    ```python
    ok = hasattr(kind, '__qualname__')
    ```

=== "Breaks"

    **Case 1**
    ```python
    getattr(cls, "run", None)
    ```

    **Case 2**
    ```python
    hasattr(kind, "_is_protocol")
    ```


### `symbolon.no-type-ignore`

never silence the checker: `# type: ignore` and `# ty: ignore` hide the failure — fix the annotation; an upstream gap is a marked cast with the diagnostic as its reason

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — deleting the pragma resurfaces the diagnostic it hid, which still has to be fixed |

=== "Passes"

    **Case 1**
    ```python
    x = 1  # noqa: E501 — the URL
    ```

    **Case 2**
    ```python
    ### the type is ignored upstream.
    ```

=== "Breaks"

    **Case 1**
    ```python
    x = f()  # type: ignore
    ```

    **Case 2**
    ```python
    x = f()  # ty: ignore[invalid-type-form]
    ```

    **Case 3**
    ```python
    x = f()  # pyright: ignore
    ```


### `symbolon.port-protocol`

a port is a Protocol: it names Protocol among its own bases

| | |
|---|---|
| Law | 9 · Expressive |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — turning a class into a Protocol changes who may implement it, which its implementers must follow |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class DatabasePort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/database.py"
    import typing


    class Provider(typing.Protocol): ...


    class DatabasePort(Provider, typing.Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol, TypeVar

    T = TypeVar("T")


    class Provider(Protocol): ...


    class DatabasePort(Provider, Protocol[T]): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class Provider(Protocol): ...


    class DatabasePort(Provider): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/database.py"
    class DatabasePort: ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/database.py"
    from abc import ABC


    class DatabasePort(ABC): ...
    ```


### `symbolon.port-suffix`

every Protocol of the project ends in Port, wherever it sits — the project's `ports/`, a package's or a category's `ports.py`, and any other module (`infra/`, `ops/` included: a shape named `Named` or `TextSink` is a port named wrong): a capability named for what the world offers (`DatabasePort`, never `PostgresPort` nor `Database`), the base of a nature (`EnginePort`, `ProcessorPort`, never `Engine`), an entity port and a need port of logic (`CheckPort`, `ClockPort`, never `Check` nor `MinuteView`): no base is exempt; rename the class and every import of it

| | |
|---|---|
| Law | 9 · Expressive |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class DatabasePort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/processors.py"
    from typing import Protocol


    class ProcessorPort(Protocol): ...


    class GraphProcessorPort(ProcessorPort, Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/providers/document.py"
    from typing import Protocol


    class IpidPort(Protocol): ...


    class DocPort(Protocol): ...
    ```

    **Case 4**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class DatabasePort(Protocol): ...


    class Row:
        id: int
    ```

    **Case 5**
    ```python title="src/pkg/logic/minutes/ports.py"
    from typing import Protocol


    class MinutePort(Protocol): ...
    ```

    **Case 6**
    ```python title="src/pkg/infra/opened.py"
    from typing import Protocol


    class NamedPort(Protocol): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/infra/opened.py"
    from typing import Protocol


    class Named(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/crypto.py"
    from typing import Protocol


    class CryptoConfig(Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/logic/minutes/ports.py"
    from typing import Protocol


    class MinuteView(Protocol): ...
    ```

    **Case 4**
    ```python title="src/pkg/logic/middlewares/introspection/ports.py"
    from typing import Protocol


    class Check(Protocol): ...
    ```

    **Case 5**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class Database(Protocol): ...
    ```

    **Case 6**
    ```python title="src/pkg/ports/database.py"
    import typing


    class PostgresDriver(Provider, typing.Protocol): ...
    ```

    **Case 7**
    ```python title="src/pkg/ports/engines.py"
    from typing import Protocol


    class Engine(Protocol): ...
    ```

    **Case 8**
    ```python title="src/pkg/ports/provider.py"
    from typing import Protocol


    class Provider(Protocol): ...
    ```

    **Case 9**
    ```python title="src/pkg/ports/providers/store.py"
    from typing import Protocol


    class Database(Protocol): ...
    ```

=== "Fixed — before"

    **Case 1**
    ```python title="src/pkg/app.py"
    from pkg.ports.database import Database


    def use(db: Database) -> Database:
        return db
    ```

    ```python title="src/pkg/drivers/pg.py"
    from pkg.ports.database import Database as Base


    class PgDriver(Base): ...
    ```

    ```python title="src/pkg/other.py"
    import pkg.ports.database as ports

    NAME = "pkg.ports.database.Database"


    def use(db: ports.Database) -> None: ...
    ```

    ```python title="src/pkg/ports/database.py"
    from typing import Protocol

    __all__ = ["Database"]


    class Database(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/introspection/ports.py"
    from typing import Protocol


    class Check(Protocol): ...
    ```

    ```python title="src/pkg/logic/middlewares/introspection/runner.py"
    from pkg.logic.middlewares.introspection.ports import Check


    class Run:
        check: Check
    ```

=== "Fixed — after"

    **Case 1**
    ```python title="src/pkg/app.py"
    from pkg.ports.database import DatabasePort


    def use(db: DatabasePort) -> DatabasePort:
        return db
    ```

    ```python title="src/pkg/drivers/pg.py"
    from pkg.ports.database import DatabasePort as Base


    class PgDriver(Base): ...
    ```

    ```python title="src/pkg/other.py"
    import pkg.ports.database as ports

    NAME = "pkg.ports.database.DatabasePort"


    def use(db: ports.DatabasePort) -> None: ...
    ```

    ```python title="src/pkg/ports/database.py"
    from typing import Protocol

    __all__ = ["DatabasePort"]


    class DatabasePort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/introspection/ports.py"
    from typing import Protocol


    class CheckPort(Protocol): ...
    ```

    ```python title="src/pkg/logic/middlewares/introspection/runner.py"
    from pkg.logic.middlewares.introspection.ports import CheckPort


    class Run:
        check: CheckPort
    ```


### `symbolon.ports-only-protocols`

`ports.py` and every module under the project's `ports/` hold only Protocols: a class of them names `typing.Protocol` among its own bases; a value a port names sits in `models.py`

| | |
|---|---|
| Law | 9 · Expressive |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — the value moves to the package's models.py and its importers follow, unless a signature of the ports module names it, which a Protocol view of the value answers and only its author designs |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/processors/ingest/ports.py"
    from typing import Protocol


    class IngestFile(Protocol):
        text: str
    ```

    **Case 2**
    ```python title="src/pkg/logic/middlewares/ports.py"
    import typing

    from pkg.ports.base import Provider


    class AttachedFile(Provider, typing.Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/providers/store.py"
    from typing import Protocol


    class StorePort(Protocol): ...


    class StoreRow(Protocol):
        text: str
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/processors/ingest/ports.py"
    from dataclasses import dataclass


    @dataclass
    class IngestRead:
        text: str
    ```

    **Case 2**
    ```python title="src/pkg/ports/providers/store.py"
    class Row: ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/engines.py"
    class Thing: ...
    ```

    **Case 4**
    ```python title="src/pkg/processors/ingest/ports.py"
    from enum import StrEnum


    class Kind(StrEnum):
        A = "a"
    ```


### `symbolon.protocol-home`

a Protocol always lives in a ports module, wherever it sits — the project's `ports/`, a package's `ports.py`, a mirror's `ports.py` (`api/lifespan/providers/ports.py`): a Protocol in `base.py`, `models.py` or an entity's module is a shape hidden where no one looks for it; `infra/` and `ops/` are no exception: a Protocol there is the shape of what the module takes, a port all the same

| | |
|---|---|
| Law | 9 · Expressive |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the Protocol moves to the ports module beside its readers and every importer follows; which ports module is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ops/ports.py"
    from typing import Protocol


    class CryptoConfigPort(Protocol):
        key: bytes
    ```

    **Case 2**
    ```python title="src/pkg/logic/ports/agents.py"
    from typing import Protocol


    class AgentPort(Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/api/lifespan/providers/ports.py"
    from typing import Protocol


    class BuiltPort(Protocol): ...
    ```

    **Case 4**
    ```python title="src/pkg/ports/engines.py"
    from typing import Protocol


    class EnginePort(Protocol): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/infra/opened.py"
    from typing import Protocol


    class Named(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/ops/crypto.py"
    from typing import Protocol


    class CryptoConfig(Protocol): ...
    ```

    **Case 3**
    ```python title="src/pkg/api/lifespan/providers/base.py"
    from typing import Protocol


    class Built(Protocol): ...
    ```

    **Case 4**
    ```python title="src/pkg/engines/cache/engine.py"
    import typing


    class Store(typing.Protocol): ...


    class CacheEngine: ...
    ```


### `symbolon.provider-lifecycle`

a provider that holds state owns its lifecycle: `__aenter__`, `__aexit__` and `health`, its own or inherited; a stateless in-process adapter (no `__init__`, no fields, no context of its own) owes none

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — what opening, closing and health mean for a resource is the provider's to write |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class SerperWebDriver:
        async def __aenter__(self): ...
        async def __aexit__(self, *exc): ...
        async def health(self): ...
    ```

    **Case 2**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class Pooled:
        async def __aenter__(self): ...
        async def __aexit__(self, *exc): ...


    class SerperWebDriver(Pooled):
        async def health(self): ...
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    from contextlib import AbstractAsyncContextManager


    class SerperWebDriver(AbstractAsyncContextManager):
        async def health(self): ...
    ```

    **Case 4**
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
        def __init__(self, url: str) -> None:
            self._url = url
    ```

    **Case 2**
    ```python title="src/pkg/providers/adapters/codec/yaml.py"
    from dataclasses import dataclass


    @dataclass
    class YamlCodecAdapter:
        width: int
    ```

    **Case 3**
    ```python title="src/pkg/providers/drivers/web/serper.py"
    class SerperWebDriver:
        async def __aenter__(self): ...
        async def __aexit__(self, *exc): ...
    ```

    **Case 4**
    ```python title="src/pkg/providers/adapters/markdown/anytomd.py"
    class Base:
        async def health(self): ...


    class AnytomdAdapter(Base):
        def __init__(self, model: str) -> None:
            self._model = model
    ```


### `symbolon.read-only-field`

a field is read-only at its surface: Mapping, Sequence or tuple, frozenset — never dict, list or set

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a read-only annotation breaks every writer of the field, and a decoder may need the concrete type |

=== "Passes"

    **Case 1**
    ```python
    class A:
        m: Mapping[str, int]
    ```

    **Case 2**
    ```python
    class A:
        messages: Annotated[list[AnyMessage], add_messages]
    ```

    **Case 3**
    ```python
    class A:
        def f(self) -> None:
            x: dict[str, int] = {}
    ```

=== "Breaks"

    **Case 1**
    ```python
    class A:
        m: dict[str, int]
    ```

    **Case 2**
    ```python
    class A(BaseSettings):
        ROUTE: dict[Line, Brand] = Field(default_factory=dict)
    ```


### `symbolon.strenum-not-literal`

a closed set of words is a StrEnum, never a Literal alias

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the enum's members are named by hand, and every string literal that meets the alias becomes a member |

=== "Passes"

    **Case 1**
    ```python
    type Postcode = Annotated[str, Meta(pattern='x')]
    ```

    **Case 2**
    ```python
    class Feed(StrEnum):
        NONE = auto()
    ```

    **Case 3**
    ```python
    def f(mode: Literal['r']) -> None: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    type Feed = Literal["none", "name"]
    ```

    **Case 2**
    ```python
    Feed = Literal["none", "name"]
    ```


### `symbolon.typed`

the types hold: ty finds no error

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ty` |
| Fix | none — ty offers no fix |

=== "Passes"

    ```python title="src/pkg/size.py"
    size: int = 1
    ```

=== "Breaks"

    ```python title="src/pkg/size.py"
    size: int = 'one'
    ```


### `symbolon.with-open-context`

every resource has a scope: a file is opened in a `with`

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: what the scope encloses is the author's |

=== "Passes"

    ```python
    def read(name: str) -> str:
        with open(name) as handle:
            return handle.read()
    ```

=== "Breaks"

    ```python
    def read(name: str) -> str:
        handle = open(name)
        return handle.read()
    ```


### `symbolon.with-open-path`

a file is opened through its `Path`, in a `with`: never the builtin `open`

| | |
|---|---|
| Law | 4 · Asynchronous |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `safe` |

=== "Passes"

    ```python
    from pathlib import Path


    def read(path: Path) -> str:
        with path.open() as handle:
            return handle.read()
    ```

=== "Breaks"

    ```python
    def read(name: str) -> str:
        with open(name) as handle:
            return handle.read()
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    def read(name: str) -> str:
        with open(name) as handle:
            return handle.read()
    ```

    **Case 2**
    ```python
    from pathlib import Path


    def read(name: str) -> str:
        with open(name, 'rb') as handle:
            return handle.read()
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    import pathlib
    def read(name: str) -> str:
        with pathlib.Path(name).open() as handle:
            return handle.read()
    ```

    **Case 2**
    ```python
    from pathlib import Path


    def read(name: str) -> str:
        with Path(name).open('rb') as handle:
            return handle.read()
    ```

