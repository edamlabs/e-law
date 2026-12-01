# KAIROS

The `eager` rules whose own set is KAIROS.

### `kairos.bounded-queue`

a queue is bounded: `Queue(maxsize=...)` is the backpressure, and an unbounded one grows under a slow consumer

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the bound is the producer's pace: too small stalls it, too large hides the slow consumer, and only the author knows the flow |

=== "Passes"

    **Case 1**
    ```python
    q: asyncio.Queue[Item] = asyncio.Queue(maxsize=100)
    ```

    **Case 2**
    ```python
    q = Queue(100)
    ```

    **Case 3**
    ```python
    q = asyncio.PriorityQueue(maxsize=size)
    ```

    **Case 4**
    ```python
    q = asyncio.Queue[int](maxsize=100)
    ```

    **Case 5**
    ```python
    q = asyncio.Queue(maxsize=n)
    ```

=== "Breaks"

    **Case 1**
    ```python
    q = asyncio.Queue()
    ```

    **Case 2**
    ```python
    q: Queue[Item] = Queue()
    ```

    **Case 3**
    ```python
    q = asyncio.PriorityQueue()
    ```

    **Case 4**
    ```python
    q = asyncio.Queue[int]()
    ```

    **Case 5**
    ```python
    q = asyncio.Queue(maxsize=0)
    ```

    **Case 6**
    ```python
    q = asyncio.Queue(0)
    ```

    **Case 7**
    ```python
    q = asyncio.Queue(maxsize=-1)
    ```


### `kairos.no-blocking-http`

the loop never blocks: an async function calls HTTP through an async client (`httpx.AsyncClient`, `aiohttp`), never `requests` or `urllib`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the async client, its session and its lifetime are the author's to choose |

=== "Passes"

    **Case 1**
    ```python
    import httpx


    async def fetch(url: str) -> bytes:
        async with httpx.AsyncClient() as client:
            return (await client.get(url)).content
    ```

    **Case 2**
    ```python
    import requests


    def fetch(url: str) -> bytes:
        return requests.get(url).content
    ```

=== "Breaks"

    ```python
    import requests


    async def fetch(url: str) -> bytes:
        return requests.get(url).content
    ```


### `kairos.no-blocking-httpx`

the loop never blocks: a sync `httpx.Client` waits for the answer; an async function awaits a call of an `httpx.AsyncClient`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the async client, its session and its lifetime are the author's to choose |

=== "Passes"

    **Case 1**
    ```python
    import httpx


    async def fetch(url: str) -> bytes:
        async with httpx.AsyncClient() as client:
            return (await client.get(url)).content
    ```

    **Case 2**
    ```python
    import httpx


    def fetch(url: str) -> bytes:
        client = httpx.Client()
        return client.get(url).content
    ```

=== "Breaks"

    ```python
    import httpx


    async def fetch(url: str) -> bytes:
        client = httpx.Client()
        return client.get(url).content
    ```


### `kairos.no-blocking-open`

the loop never blocks: a file is read off the loop, `await asyncio.to_thread(path.read_text)` or an async path such as `anyio.Path`, never the builtin `open`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: offloading to a thread or switching to an async file is a choice of the author's |

=== "Passes"

    **Case 1**
    ```python
    import asyncio
    from pathlib import Path


    async def read(path: Path) -> str:
        return await asyncio.to_thread(path.read_text)
    ```

    **Case 2**
    ```python
    def read(name: str) -> str:
        with open(name) as handle:
            return handle.read()
    ```

=== "Breaks"

    ```python
    async def read(name: str) -> str:
        with open(name) as handle:
            return handle.read()
    ```


### `kairos.no-blocking-run`

the loop never blocks: an async function runs a command with `await asyncio.create_subprocess_exec(...)` then `await process.communicate()`, never `subprocess.run` or `os.system`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the pipes, the awaits on the process and its cleanup change with the call |

=== "Passes"

    **Case 1**
    ```python
    import asyncio


    async def run() -> None:
        process = await asyncio.create_subprocess_exec('ls')
        await process.communicate()
    ```

    **Case 2**
    ```python
    import subprocess


    def run() -> None:
        subprocess.run(['ls'], check=True)
    ```

=== "Breaks"

    **Case 1**
    ```python
    import subprocess


    async def run() -> None:
        subprocess.run(['ls'], check=True)
    ```

    **Case 2**
    ```python
    import os


    async def run() -> None:
        os.system('ls')
    ```


### `kairos.no-blocking-sleep`

the loop never blocks: an async function sleeps with `await asyncio.sleep(...)`, never `time.sleep`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the call becomes an await and the import it needs is the author's |

=== "Passes"

    **Case 1**
    ```python
    import asyncio


    async def wait() -> None:
        await asyncio.sleep(1)
    ```

    **Case 2**
    ```python
    import time


    def wait() -> None:
        time.sleep(1)
    ```

=== "Breaks"

    ```python
    import time


    async def wait() -> None:
        time.sleep(1)
    ```


### `kairos.no-blocking-spawn`

the loop never blocks: an async function starts a process with `await asyncio.create_subprocess_exec(...)`, never `subprocess.Popen` or `os.popen`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the pipes, the awaits on the process and its cleanup change with the call |

=== "Passes"

    **Case 1**
    ```python
    import asyncio


    async def start() -> None:
        await asyncio.create_subprocess_exec('ls')
    ```

    **Case 2**
    ```python
    import subprocess


    def start() -> None:
        subprocess.Popen(['ls'])
    ```

=== "Breaks"

    ```python
    import subprocess


    async def start() -> None:
        subprocess.Popen(['ls'])
    ```


### `kairos.no-blocking-wait`

the loop never blocks: an async function waits for a process with `await process.wait()` of an asyncio subprocess, never `os.wait` or `os.waitpid`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the process has to be started by asyncio for it to be awaited |

=== "Passes"

    ```python
    import os


    def reap(pid: int) -> None:
        os.waitpid(pid, 0)
    ```

=== "Breaks"

    ```python
    import os


    async def reap(pid: int) -> None:
        os.waitpid(pid, 0)
    ```


### `kairos.no-method-cache`

no @cache or @lru_cache on a method: it keys on self and the instance never dies; a module-level function of the fields, or cached_property

| | |
|---|---|
| Law | 19 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which fields the value really reads, and so the pure function it becomes, is the author's to name |

=== "Passes"

    **Case 1**
    ```python
    @cache
    def load(path: str) -> bytes: ...
    ```

    **Case 2**
    ```python
    class Store:
        @cached_property
        def size(self) -> int: ...
    ```

    **Case 3**
    ```python
    class Store:
        @staticmethod
        @cache
        def parse(text: str) -> int: ...
    ```

    **Case 4**
    ```python
    class Store:
        @classmethod
        @cache
        def hints(cls) -> tuple[str, ...]: ...
    ```

=== "Breaks"

    **Case 1**
    ```python
    class Store:
        @cache
        def size(self) -> int: ...
    ```

    **Case 2**
    ```python
    class Store:
        @functools.lru_cache(maxsize=32)
        def size(self) -> int: ...
    ```

    **Case 3**
    ```python
    class Store:
        @lru_cache
        async def size(self) -> int: ...
    ```


### `kairos.no-nested-wait-for`

never nest wait_for: one deadline over the whole block is `async with asyncio.timeout(...)`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the inner and the outer deadline may differ, and which one the block keeps is the author's to say |

=== "Passes"

    **Case 1**
    ```python
    async def run() -> None:
        await asyncio.wait_for(fetch(), 5)
    ```

    **Case 2**
    ```python
    async def run() -> None:
        async with asyncio.timeout(5):
            await fetch()
    ```

=== "Breaks"

    **Case 1**
    ```python
    async def run() -> None:
        await asyncio.wait_for(asyncio.wait_for(fetch(), 1), 5)
    ```

    **Case 2**
    ```python
    async def run() -> None:
        await wait_for(wait_for(fetch(), 1), 5)
    ```


### `kairos.no-orphan-task`

no orphan tasks: a task belongs to a TaskGroup, or its reference is kept

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: which group owns the task is the author's |

=== "Passes"

    ```python
    import asyncio


    async def run() -> None:
        async with asyncio.TaskGroup() as group:
            group.create_task(run())
    ```

=== "Breaks"

    ```python
    import asyncio


    async def run() -> None:
        asyncio.create_task(run())
    ```


### `kairos.no-swallow-cancel`

cancellation is never swallowed: `CancelledError` is cleaned up after and raised again, or the task above never stops

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — what the handler cleans up before it raises again is the author's: only the `raise` is certain |

=== "Passes"

    **Case 1**
    ```python
    async def run() -> None:
        try:
            await work()
        except asyncio.CancelledError:
            await release()
            raise
    ```

    **Case 2**
    ```python
    async def stop(task: asyncio.Task[None]) -> None:
        task.cancel()
        try:
            await task
        except asyncio.CancelledError:
            pass
    ```

    **Case 3**
    ```python
    async def run() -> None:
        try:
            await work()
        except ValueError:
            pass
    ```

    **Case 4**
    ```python
    async def settle(job: asyncio.Future[None]) -> None:
        first = None
        try:
            await asyncio.shield(job)
        except asyncio.CancelledError as cancelled:
            first = cancelled
        if first:
            raise first
    ```

    **Case 5**
    ```python
    def read(task: asyncio.Task[int]) -> int | None:
        try:
            return task.result()
        except asyncio.CancelledError:
            return None
    ```

=== "Breaks"

    **Case 1**
    ```python
    async def run() -> None:
        try:
            await work()
        except asyncio.CancelledError:
            pass
    ```

    **Case 2**
    ```python
    async def run() -> None:
        try:
            await work()
        except ValueError:
            pass
        except asyncio.CancelledError:
            pass
    ```

    **Case 3**
    ```python
    async def run() -> None:
        try:
            await work()
        except CancelledError:
            return None
    ```

    **Case 4**
    ```python
    async def run() -> None:
        try:
            await work()
        except (ValueError, asyncio.CancelledError):
            log()
    ```


### `kairos.no-yield-in-scope`

an async generator never yields inside a TaskGroup, a timeout or a cancel scope: the scope stays open while the consumer is away; collect inside the scope and yield after it, or make it an `@asynccontextmanager`

| | |
|---|---|
| Law | 14 · Asynchronous |
| Sets | KAIROS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — moving the yield out of the scope changes what the scope covers, and which side the consumer's work belongs to is the author's |

=== "Passes"

    **Case 1**
    ```python
    async def gen():
        async with asyncio.TaskGroup() as group:
            group.create_task(work())
        yield 1
    ```

    **Case 2**
    ```python
    @asynccontextmanager
    async def scope():
        async with asyncio.TaskGroup() as group:
            yield group
    ```

    **Case 3**
    ```python
    async def gen():
        async with lock:
            yield 1
    ```

    **Case 4**
    ```python
    @pytest.fixture
    async def group():
        async with asyncio.timeout(5):
            yield 1
    ```

=== "Breaks"

    **Case 1**
    ```python
    async def gen():
        async with asyncio.TaskGroup() as group:
            group.create_task(work())
            yield 1
    ```

    **Case 2**
    ```python
    async def gen():
        async with asyncio.timeout(5):
            yield await read()
    ```

    **Case 3**
    ```python
    async def gen():
        async with anyio.create_task_group() as group:
            for item in items:
                yield item
    ```

