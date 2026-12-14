# PHRONESIS

The `eager` rules whose own set is PHRONESIS.

### `phronesis.no-orphan-module`

no module of `src/` imports it and it is no door (the app, the main, a command, a runner or an op is one): dead, or loaded by a path or a name no import writes — a test that imports it does not keep it alive, only what runs does; a module only a dead one imports shows once that one goes

| | |
|---|---|
| Law | 10 · Economical |
| Sets | PHRONESIS |
| Severity | `error` |
| Engine | `graph` |
| Fix | none — a module nothing imports may still be run by path or by name: whether it is dead is read, never guessed |

=== "Passes"

    **Case 1**
    ```python title="src/pkg/app.py"
    from pkg.infra import settings
    ```

    ```python title="src/pkg/infra/settings.py"
    DEBUG = False
    ```

    ```python title="src/pkg/main.py"
    from pkg import app
    ```

    **Case 2**
    ```python title="src/pkg/__main__.py"
    import pkg.cli.run
    ```

    ```python title="src/pkg/cli/run.py"
    x = 1
    ```

    **Case 3**
    ```python title="src/pkg/__init__.py"
    """The package."""
    ```

    ```python title="src/pkg/cli/main.py"
    from pkg import version
    ```

    **Case 4**
    ```python title="src/pkg/app.py"
    class App: ...
    ```

    ```python title="src/pkg/main.py"
    from pkg.app import App
    ```

    ```python title="tests/conftest.py"
    import pytest
    ```

    ```python title="tests/unit/pkg/test_app.py"
    from pkg.app import App
    ```

    **Case 5**
    ```python title="src/pkg/api/app.py"
    from pkg.api import routes
    ```

    ```python title="src/pkg/api/routes.py"
    x = 1
    ```

    **Case 6**
    ```python title="src/pkg/cli/commands/schedule.py"
    x = 1
    ```

    ```python title="src/pkg/main.py"
    x = 1
    ```

    ```python title="src/pkg/ops/logo.py"
    x = 1
    ```

    ```python title="src/pkg/runners/owned/note/dates.py"
    x = 1
    ```

=== "Breaks"

    **Case 1**
    ```python title="src/pkg/app.py"
    x = 1
    ```

    ```python title="src/pkg/dead.py"
    y = 2
    ```

    ```python title="src/pkg/main.py"
    from pkg import app
    ```

    ```python title="tests/unit/pkg/test_dead.py"
    from pkg.dead import y
    ```

    **Case 2**
    ```python title="src/pkg/app.py"
    x = 1
    ```

    ```python title="src/pkg/dead.py"
    y = 2
    ```

    ```python title="src/pkg/main.py"
    from pkg import app
    ```

    **Case 3**
    ```python title="src/pkg/loop.py"
    import pkg.loop
    ```

    ```python title="src/pkg/main.py"
    x = 1
    ```

