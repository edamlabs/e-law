# Install

e-law is one Rust binary, published as a Python package so uv installs it anywhere.

```bash
uv tool install 'e-law[python]'       # the tool on your PATH
uv add --dev 'e-law[python]'          # or pinned in a project: uv.lock holds it, `uv sync` in CI
```

| Extra | Brings | For |
|---|---|---|
| `python` | ruff, ty, tach | the Python catalogs that call them |
| `git` | prek | git hooks |

The core depends on nothing: a catalog that calls an engine you did not install says which extra brings it.

```text
ruff: not found beside law, in .venv/bin nor on PATH; needed by `banks.no-print`, …;
install it with e-law: `uv tool install 'e-law[python]'` or `uv add --dev 'e-law[python]'`
```

`law` looks for those engines beside itself first, then in the project's `.venv/bin`, then on `PATH`.

## Platforms

Wheels for Linux x86_64 and aarch64; the source distribution builds anywhere a Rust toolchain does.
