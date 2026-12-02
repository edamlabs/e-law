# LEXIS

The `eager` rules whose own set is LEXIS.

### `lexis.comprehension`

expressions over statements: a list built in a loop is a comprehension

| | |
|---|---|
| Law | 7 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    ```python
    def double(items: list[int]) -> list[int]:
        return [item * 2 for item in items]
    ```

=== "Breaks"

    ```python
    def double(items: list[int]) -> list[int]:
        out = []
        for item in items:
            out.append(item * 2)
        return out
    ```

=== "Fixed — before"

    ```python
    def double(items: list[int]) -> list[int]:
        out = []
        for item in items:
            out.append(item * 2)
        return out
    ```

=== "Fixed — after"

    ```python
    def double(items: list[int]) -> list[int]:
        out = [item * 2 for item in items]
        return out
    ```


### `lexis.guard-only`

an if holds one statement (a guard); more is a branch — dispatch or match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the block becomes a method or a handler whose name and home the author has to give |

=== "Passes"

    **Case 1**
    ```python
    if not ok:
        # why
        raise Error
    ```

    **Case 2**
    ```python
    if TYPE_CHECKING:
        from a import b
        from c import d
    ```

    **Case 3**
    ```python
    if not ok:
        msg = f'bad {ok}'
        raise Error(msg)
    ```

    **Case 4**
    ```python
    if unknown := a - b:
        msg = ', '.join(unknown)
        raise Error(msg)
    ```

=== "Breaks"

    **Case 1**
    ```python
    if ok:
        a = 1
        b = 2
    ```

    **Case 2**
    ```python
    if ok:
        a = 1
        b = 2
        raise Error(a)
    ```

    **Case 3**
    ```python
    if ok:
        a = 1
        log(a)
    ```


### `lexis.if-else-ternary`

a binary assignment is a ternary, never an if/else block

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    ```python
    def pick(flag: bool) -> int:
        value = 1 if flag else 2
        return value
    ```

=== "Breaks"

    ```python
    def pick(flag: bool) -> int:
        if flag:
            value = 1
        else:
            value = 2
        return value
    ```

=== "Fixed — before"

    ```python
    def pick(flag: bool) -> int:
        if flag:
            value = 1
        else:
            value = 2
        return value
    ```

=== "Fixed — after"

    ```python
    def pick(flag: bool) -> int:
        value = 1 if flag else 2
        return value
    ```


### `lexis.no-abc-port`

a port is a Protocol, never an ABC: structure meets it, no implementer inherits a base to be one

| | |
|---|---|
| Law | 18 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `profile` |
| Fix | none — dropping the ABC turns nominal implementers structural, which each of them must be checked against |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    from typing import Protocol


    class DatabasePort(Protocol): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/database.py"
    from abc import ABC


    class Row(ABC): ...
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/ports/database.py"
    from abc import ABC


    class DatabasePort(ABC): ...
    ```

    **Case 2**
    ```python title="src/pkg/ports/database.py"
    import abc


    class DatabasePort(abc.ABC): ...
    ```

    **Case 3**
    ```python title="src/pkg/ports/database.py"
    from abc import ABC


    class Base(ABC): ...


    class DatabasePort(Base): ...
    ```

    **Case 4**
    ```python title="src/pkg/ports/database.py"
    from abc import ABC

    from pkg.missing import Base


    class DatabasePort(Base, ABC):
        spec: ClassVar[ProviderSpec]
    ```

    **Case 5**
    ```python title="src/pkg/ports/database.py"
    from contextlib import AbstractContextManager


    class DatabasePort(AbstractContextManager): ...
    ```


### `lexis.no-double-cast`

a collection cast inside a cast copies twice: sorted, set, tuple and list take the iterable itself

| | |
|---|---|
| Law | 3 · Economical |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    ```python
    ranked = sorted(items)
    unique = set(items)
    ```

=== "Breaks"

    **Case 1**
    ```python
    ranked = sorted(list(items))
    ```

    **Case 2**
    ```python
    unique = set(sorted(items))
    ```

=== "Fixed — before"

    ```python
    ranked = sorted(list(items))
    ```

=== "Fixed — after"

    ```python
    ranked = sorted(items)
    ```


### `lexis.no-dunder-getter`

no method that does what a dunder does: the object answers `str(x)`, `x == y`, `len(x)`, `bool(x)`, `x[k]`, `hash(x)` and `x < y` itself, so `to_str`, `equals`, `is_empty`, `get_item`, `hash_code` or `compare_to` become `__str__`, `__eq__`, `__bool__`, `__getitem__`, `__hash__` or `__lt__`

| | |
|---|---|
| Law | 8 · Expressive |
| Sets | LEXIS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — renaming the method to its dunder changes how every caller reaches it, and the dunder's contract (arity, return type) is the author's to meet |

=== "Passes"

    **Case 1**
    ```python
    class Money:
        def __str__(self) -> str:
            return f'{self.amount}'
    ```

    **Case 2**
    ```python
    def to_str(value: int) -> str:
        return str(value)
    ```

    **Case 3**
    ```python
    class Money:
        def to_cents(self) -> int:
            return self.cents
    ```

    **Case 4**
    ```python
    class Convertor:
        def to_string(self, value: int) -> str:
            return str(value)
    ```

    **Case 5**
    ```python
    class Queue:
        async def is_empty(self, task_id: str) -> bool: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class Money:
        def to_str(self) -> str:
            return f'{self.amount}'
    ```

    **Case 2**
    ```python
    class Money:
        def equals(self, other: 'Money') -> bool:
            return self.cents == other.cents
    ```

    **Case 3**
    ```python
    class Basket:
        @property
        def is_empty(self) -> bool:
            return not self.items
    ```

    **Case 4**
    ```python
    class Basket:
        async def get_item(self, key: str) -> Item: ...
    ```


### `lexis.no-elif`

if/elif is a decision table nobody wrote down: typed dispatch, a frozen mapping or match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the table's keys, typed dispatch or match-case has to be chosen, not derived from the branches |

=== "Passes"

    ```python
    x = a if b else c
    ```

=== "Breaks"

    ```python
    if a:
        x = 1
    elif b:
        x = 2
    ```


### `lexis.no-if-else`

if/else is never a statement: a ternary, match-case or dispatch

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a ternary only fits two single assignments to one name; any other body needs a mechanism chosen by hand |

=== "Passes"

    **Case 1**
    ```python
    x = a if b else c
    ```

    **Case 2**
    ```python
    if not ok:
        raise Error
    ```

=== "Breaks"

    **Case 1**
    ```python
    if a:
        x = 1
    else:
        x = 2
    ```

    **Case 2**
    ```python
    if a:
        x = 1
    else:
        if b:
            x = 2
    ```


### `lexis.no-if-twice`

two ifs in a row mean the mechanism is wrong: dispatch or match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — two guards may be independent or one table, and the code alone does not say which |

=== "Passes"

    ```python
    if a:
        raise Error
    x = 1
    ```

=== "Breaks"

    ```python
    if a:
        raise A
    if b:
        raise B
    ```


### `lexis.no-isinstance-chain`

an isinstance chain is hand-written multiple dispatch: ovld, or class patterns in match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — folding into a tuple keeps the chain; the dispatch that replaces it splits the code that follows |

=== "Passes"

    **Case 1**
    ```python
    ok = isinstance(x, (A, B))
    ```

    **Case 2**
    ```python
    ok = isinstance(node, Constant) and isinstance(node.value, str)
    ```

    **Case 3**
    ```python
    if isinstance(x, A):
        run()
    elif other:
        run()
    ```

=== "Breaks"

    **Case 1**
    ```python
    ok = isinstance(x, A) or isinstance(x, B)
    ```

    **Case 2**
    ```python
    if isinstance(x, A):
        return 1
    elif isinstance(x, B):
        return 2
    ```


### `lexis.no-list-in-call`

a list built to feed sum, min, max, any or all is a generator: drop the brackets, and any/all stop at the first answer

| | |
|---|---|
| Law | 3 · Economical |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    total = sum(n * 2 for n in items)
    found = any(n for n in items)
    ```

    **Case 2**
    ```python
    rows = [n * 2 for n in items]
    total = sum(rows)
    ```

=== "Breaks"

    **Case 1**
    ```python
    total = sum([n * 2 for n in items])
    ```

    **Case 2**
    ```python
    found = any([n for n in items if n])
    ```

    **Case 3**
    ```python
    lowest = min([len(n) for n in items])
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    total = sum([n * 2 for n in items])
    ```

    **Case 2**
    ```python
    found = all([n for n in items if n])
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    total = sum(n * 2 for n in items)
    ```

    **Case 2**
    ```python
    found = all(n for n in items if n)
    ```


### `lexis.no-list-in-set`

set([... for ...]) builds a list to throw it away: a set comprehension `{... for ...}`

| | |
|---|---|
| Law | 3 · Economical |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    names = {n.name for n in items}
    ```

    **Case 2**
    ```python
    names = set(items)
    ```

=== "Breaks"

    ```python
    names = set([n.name for n in items])
    ```

=== "Fixed — before"

    ```python
    names = set([n.name for n in items])
    ```

=== "Fixed — after"

    ```python
    names = {n.name for n in items}
    ```


### `lexis.no-list-to-consumer`

list(x) fed to sum, min, max, any, all or frozenset is a copy nobody reads twice: pass x itself

| | |
|---|---|
| Law | 3 · Economical |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — dropping list() is exact for sum, min and max, but any and all then stop at the first answer, which a generator with side effects may not survive: the author reads the source |

=== "Passes"

    **Case 1**
    ```python
    total = sum(items)
    ```

    **Case 2**
    ```python
    rows = list(stream)
    total = sum(rows)
    biggest = max(rows)
    ```

    **Case 3**
    ```python
    ranked = sorted(items)
    ```

=== "Breaks"

    **Case 1**
    ```python
    total = sum(list(items))
    ```

    **Case 2**
    ```python
    found = any(list(n for n in items))
    ```

    **Case 3**
    ```python
    biggest = max(list(items), key=len)
    ```


### `lexis.no-loop`

no for, no while: comprehensions and functional operators (inside an async def only a loop that must suspend: a while that awaits, a for that yields — an async generator has no yield from — or an async for that awaits)

| | |
|---|---|
| Law | 3 · Economical |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — a loop body mixes traversal, selection and effects that only a person can split into a pipeline |

=== "Passes"

    **Case 1**
    ```python
    y = [v for v in xs]
    ```

    **Case 2**
    ```python
    async def a():
        while True:
            await tick()
    ```

    **Case 3**
    ```python
    async def a():
        while more:
            page = await get()
            for i in page:
                yield i
    ```

    **Case 4**
    ```python
    async def a():
        async for x in xs:
            yield x
    ```

    **Case 5**
    ```python
    async def a():
        async for x in xs:
            await f(x)
    ```

    **Case 6**
    ```python
    async def a():
        async with anyio.create_task_group() as tg:
            async for sub in feed:
                tg.start_soon(handle, sub)
    ```

    **Case 7**
    ```python
    async def a():
        async with asyncio.TaskGroup() as tg:
            for job in jobs:
                tg.create_task(run(job))
    ```

=== "Breaks"

    **Case 1**
    ```python
    async def a():
        async for sub in feed:
            tg.start_soon(handle, sub)
            count += 1
    ```

    **Case 2**
    ```python
    async def a():
        async for sub in feed:
            handle(sub)
    ```

    **Case 3**
    ```python
    for x in xs:
        f(x)
    ```

    **Case 4**
    ```python
    while running:
        step()
    ```

    **Case 5**
    ```python
    async def a():
        async for x in xs:
            f(x)
    ```

    **Case 6**
    ```python
    async def a():
        for x in xs:
            await f(x)
    ```

    **Case 7**
    ```python
    async def a():
        while running:
            step()
    ```

    **Case 8**
    ```python
    def a():
        for x in xs:
            yield x
    ```

    **Case 9**
    ```python
    def a():
        while True:
            yield next(it)
    ```


### `lexis.no-nested-if`

never an if inside an if: the cascade is a table — dispatch or match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — merging conditions with `and` changes what the outer branch does when the inner one fails |

=== "Passes"

    ```python
    if a:
        raise Error
    ```

=== "Breaks"

    ```python
    if a:
        if b:
            raise Error
    ```


### `lexis.no-nested-ternary`

a ternary never nests: a cascade of them is a table — dispatch or match-case

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the cascade's keys and its table's home are a design, not a rewrite |

=== "Passes"

    **Case 1**
    ```python
    x = a if b else c
    ```

    **Case 2**
    ```python
    x = f(a if b else c, d) if e else g
    ```

    **Case 3**
    ```python
    x = {'k': a if b else c} if e else g
    ```

    **Case 4**
    ```python
    x = f'{a if b else c}' if e else g
    ```

    **Case 5**
    ```python
    x = (lambda: a if b else c) if e else g
    ```

=== "Breaks"

    **Case 1**
    ```python
    x = a if b else c if d else e
    ```

    **Case 2**
    ```python
    x = (a if b else c) if d else e
    ```


### `lexis.opened-descriptor`

a provider's resource read before open is an `Opened[T]` descriptor (ports/provider), never a hand-written `case None: raise`

| | |
|---|---|
| Law | 8 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the string only marks a guard; the attribute it protects has to be found and retyped as the descriptor |

=== "Passes"

    ```python
    msg = f"cannot open {name}: {failure}"
    ```

=== "Breaks"

    ```python
    msg = "CacheDriver is not open: the lifespan opens it"
    ```


### `lexis.slots-dataclass`

a dataclass declares its slots: `@dataclass(slots=True)`, frozen too unless the object must change

| | |
|---|---|
| Law | 8 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — slots forbid a per-instance __dict__, and a class that assigns an attribute outside its fields breaks only once it runs |

=== "Passes"

    **Case 1**
    ```python
    @dataclass(slots=True, frozen=True)
    class Row:
        id: int
    ```

    **Case 2**
    ```python
    @dataclasses.dataclass(slots=True)
    class Row:
        id: int
    ```

    **Case 3**
    ```python
    @frozen
    class Row:
        id: int
    ```

    **Case 4**
    ```python
    @dataclass
    def run() -> None: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    @dataclass
    class Row:
        id: int
    ```

    **Case 2**
    ```python
    @dataclass()
    class Row:
        id: int
    ```

    **Case 3**
    ```python
    @dataclass(frozen=True)
    class Row:
        id: int
    ```

    **Case 4**
    ```python
    @dataclasses.dataclass(kw_only=True)
    class Row:
        id: int
    ```

    **Case 5**
    ```python
    @dataclass(frozen=True)  # slots=True
    class Row:
        id: int
    ```

    **Case 6**
    ```python
    @dataclass  # slots=True
    class Row:
        id: int
    ```


### `lexis.twin-entity`

one class is written once: two classes of a folder whose bodies are the same but for their name and docstrings (CarAgent and MotoAgent, line for line) are a base written twice — lift the body to the category's base.py and let each keep only what differs

| | |
|---|---|
| Law | 18 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — what the base keeps and what each entity overrides is design |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/logic/agents/car.py"
    from pkg.logic.agents.base import LineAgent


    class CarAgent(LineAgent):
        """The car line."""

        line = "car"
    ```

    ```python title="src/pkg/logic/agents/moto.py"
    from pkg.logic.agents.base import LineAgent


    class MotoAgent(LineAgent):
        """The moto line."""

        line = "moto"
    ```

    **Case 2**
    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        async def run(self, state: dict) -> dict:
            reply = await self.model.invoke(state['messages'], tools=self.tools, effort='low')
            return {'messages': [reply], 'line': 'car'}
    ```

    ```python title="src/pkg/logic/agents/moto.py"
    class MotoAgent:
        async def run(self, state: dict) -> dict:
            reply = await self.model.invoke(state['messages'], tools=self.tools, effort='high')
            return {'messages': [reply], 'line': 'moto'}
    ```

=== "Breaks"

    ```python title="src/pkg/logic/agents/car.py"
    class CarAgent:
        """The car line."""

        async def run(self, state: dict) -> dict:
            reply = await self.model.invoke(state['messages'], tools=self.tools)
            return {'messages': [reply], 'agent': CarAgent.__name__}
    ```

    ```python title="src/pkg/logic/agents/moto.py"
    class MotoAgent:
        """The moto line."""

        async def run(self, state: dict) -> dict:
            reply = await self.model.invoke(state['messages'], tools=self.tools)
            return {'messages': [reply], 'agent': MotoAgent.__name__}
    ```

