# Hooks

e-law is the check a coding agent runs on what it just wrote: after every edit the fast check of that file, at the end
of every turn the whole project. A finding of severity error goes back to the model, which fixes it before going on;
a warning never blocks.

## Install

```sh
uv tool install 'e-law[python]'                 # law, with ruff, ty and tach beside it
law hooks install                               # this project: Claude Code and OpenCode
law hooks install --scope user                  # every project of this user
law hooks install --harness claude              # one harness
law hooks install --law 'uv run law'            # a project's pinned law (uv add --dev 'e-law[python]')
law hooks status                                # what is installed where
law hooks uninstall                             # e-law's hooks out, the rest of each file untouched
```

| Harness | Project | User | What runs |
|---|---|---|---|
| Claude Code | `.claude/settings.json` | `~/.claude/settings.json` | `PostToolUse` (Edit, Write, MultiEdit, NotebookEdit) → `law hook edit`; `Stop` → `law hook stop` |
| OpenCode | `.opencode/plugins/e-law.js` | `~/.config/opencode/plugins/e-law.js` | after an edit or a write → `law hook edit`, its findings appended to the tool's result; a turn that succeeds → `law hook stop`, its exit 2 reopening the turn |

Installing twice writes each hook once; the settings keep their keys and their order, and uninstalling leaves them as
they were.

## What a hook does

`law hook edit` and `law hook stop` read the JSON Claude Code sends on stdin (`cwd`, `tool_input.file_path`,
`stop_hook_active`); OpenCode's plugin sends the same.

- `edit`: `law check --fast` on the file — the per-file engines and the tree, no graph, ty or tach, in milliseconds.
- `stop`: the whole check. When the turn was already reopened once (`stop_hook_active`), it lets the turn end.
- An error exits 2 with the findings on stderr, which the harness hands the model; anything else exits 0. A directory
  with no configuration is never judged.

`[tool.law.rules]` and an adoption hold: a project that wants the hooks advisory sets `ALL = "warn"`.

## Extras

The core depends on nothing; a language's external engines come as an extra: `e-law[python]` brings ruff, ty and
tach; `e-law[git]` brings prek. A missing engine is a fault that names its extra.
