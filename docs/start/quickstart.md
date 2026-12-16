# Run it in 3 steps

## 1. Configure

```toml
# pyproject.toml
[tool.law]
roots = ["src", "tests"]
catalog = ["eager"]                    # tracked in the project: .law/catalog/eager/
```

## 2. Check

```bash
law check
```

```text
src/shop/logic/cart.py:4:5: lexis.no-elif if/elif is a decision table nobody wrote down: typed dispatch, a frozen mapping or match-case
src/shop/__init__.py:1:1: ost.no-init no `__init__.py`: the tree is a namespace package, a folder is a package by its path

Found 2 findings (2 errors, 0 warnings).
```

Each line names the file, the rule and the remedy. The exit code is 1 on an error, 0 when only warnings remain, 2 on a
fault (a bad configuration, a missing engine).

## 3. Fix, and wire it in

```bash
law check --fix            # the safe fixes
law check --fix-into       # every fix on a copy beside the project, checked again
law hooks install          # Claude Code and OpenCode check every edit from now on
```

Then read a rule whole:

```bash
law rule lexis.no-elif     # message, scope, severity, fix, cases
```
