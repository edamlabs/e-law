# ELENCHOS

The `eager` rules whose own set is ELENCHOS.

### `elenchos.async-test`

a test is `async def`: every test of the house is a coroutine, so a sync one is written `async def test_...` and keeps its body

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — turning a test into a coroutine breaks the ones that start their own loop (`asyncio.run`) or wait with blocking calls, which only the author sees |

=== "Passes"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    async def test_run() -> None:
        assert await run() == 1
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    import pytest


    @pytest.mark.parametrize('n', [1, 2])
    async def test_run(n: int) -> None:
        assert n
    ```

    **Case 3**
    ```python title="tests/unit/test_run.py"
    def helper() -> int:
        return 1


    async def test_run() -> None:
        assert helper()
    ```

    **Case 4**
    ```python title="tests/benchmark/test_run.py"
    def test_run(benchmark) -> None:
        benchmark(run)
    ```

=== "Breaks"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    def test_run() -> None:
        assert run() == 1
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    import pytest


    @pytest.mark.parametrize('n', [1, 2])
    def test_run(n: int) -> None:
        assert n
    ```


### `elenchos.mocker-only`

mock through the `mocker` fixture of pytest-mock, never `unittest.mock`

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — the fixture that carries the patch, and what it patches, is the author's |

=== "Passes"

    ```python title="tests/unit/test_run.py"
    def test_run(mocker) -> None:
        mocker.patch('pkg.run')
    ```

=== "Breaks"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    from unittest.mock import patch
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    from unittest import mock
    ```


### `elenchos.no-cover-pragma`

a red is never hidden: no `# pragma: no cover`, the untested branch is tested or deleted

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the branch it hides is either dead and goes, or live and wants its test, and only the author knows which |

=== "Passes"

    **Case 1**
    ```python
    x = 1  # noqa: E501
    ```

    **Case 2**
    ```python
    def run() -> None:
        raise NotImplementedError
    ```

    **Case 3**
    ```python
    x = 1  # Pragma: no cover
    ```

=== "Breaks"

    **Case 1**
    ```python
    def run() -> None:  # pragma: no cover
        ...
    ```

    **Case 2**
    ```python
    x = 1  # pragma: nocover
    ```

    **Case 3**
    ```python
    x = 1  # pragma:   no   cover
    ```

    **Case 4**
    ```python
    x = 1  # PRAGMA: NO COVER
    ```

    **Case 5**
    ```python
    x = 1  #pragma no cover
    ```

    **Case 6**
    ```python
    if TYPE_CHECKING:  # pragma:no cover
        from a import b
    ```


### `elenchos.no-ghost-skip`

a red is never hidden: no skip, xfail or importorskip; a test that cannot run errors

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — whether the test is fixed, rewritten or deleted is the author's |

=== "Passes"

    ```python title="tests/unit/test_run.py"
    import pytest


    @pytest.mark.parametrize('n', [1, 2])
    def test_run(n: int) -> None:
        assert n
    ```

=== "Breaks"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    import pytest


    def test_run() -> None:
        pytest.skip('later')
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    import pytest


    @pytest.mark.xfail
    def test_run() -> None: ...
    ```

    **Case 3**
    ```python title="tests/unit/test_run.py"
    import pytest

    lib = pytest.importorskip('lib')
    ```


### `elenchos.no-swallow-pass`

a failure is never swallowed: no `except` that only passes

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: what the failure means here is the author's |

=== "Passes"

    ```python
    try:
        run()
    except ValueError as error:
        raise KeyError('k') from error
    ```

=== "Breaks"

    **Case 1**
    ```python
    try:
        run()
    except Exception:
        pass
    ```

    **Case 2**
    ```python
    try:
        run()
    except ValueError:
        pass
    ```


### `elenchos.no-swallow-raises`

a test proves the failure it names: `pytest.raises` with a `match`, or the precise exception

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff offers no fix: the message the failure must carry is the author's |

=== "Passes"

    ```python
    import pytest


    def test_run() -> None:
        with pytest.raises(ValueError, match='bad'):
            run()
    ```

=== "Breaks"

    ```python
    import pytest


    def test_run() -> None:
        with pytest.raises(ValueError):
            run()
    ```


### `elenchos.no-test-class`

no test classes: a test is a function, one behaviour; what its tests share is a fixture of the narrowest conftest

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the class's setup becomes fixtures and its methods become functions, each taking the fixtures it used: a rewrite of the file |

=== "Passes"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    async def test_run() -> None:
        assert await run() == 1
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    class Fake:
        def run(self) -> int:
            return 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="tests/unit/test_run.py"
    class TestRun:
        async def test_one(self) -> None:
            assert await run() == 1
    ```

    **Case 2**
    ```python title="tests/unit/test_run.py"
    class RunSuite:
        def test_one(self) -> None:
            assert run() == 1
    ```


### `elenchos.test-module-only`

a test module holds tests and nothing else: no top-level class and no function that is not a `test_*` — a fake, a helper, a factory or a fixture is a fixture of the narrowest conftest (`conftest.py`, `confmodels.py`)

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which conftest the helper or the fixture moves to, and whether it is a fixture at all, is the author's to say |

=== "Passes"

    **Case 1**
    ```python title="tests/unit/pkg/test_run.py"
    async def test_run() -> None:
        assert await run() == 1
    ```

    **Case 2**
    ```python title="tests/unit/pkg/test_run.py"
    import pytest


    @pytest.mark.parametrize("x", [1])
    async def test_run(x: int) -> None:
        def inner() -> int:
            return x

        assert inner() == 1
    ```

    **Case 3**
    ```python title="tests/unit/pkg/conftest.py"
    import pytest


    @pytest.fixture
    def fake() -> int:
        return 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="tests/unit/pkg/test_run.py"
    def helper() -> int:
        return 1


    async def test_run() -> None:
        assert helper() == 1
    ```

    **Case 2**
    ```python title="tests/unit/pkg/test_run.py"
    class Fake:
        def run(self) -> int:
            return 1


    async def test_run() -> None:
        assert Fake().run() == 1
    ```

    **Case 3**
    ```python title="tests/integration/pkg/test_run.py"
    import pytest


    @pytest.fixture
    def fake() -> int:
        return 1


    async def test_run(fake: int) -> None:
        assert fake == 1
    ```

