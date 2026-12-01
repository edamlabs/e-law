<div class="rx-hero" markdown>

![e-law](assets/logo.svg)

**The law of a codebase, as deterministic rules.** e-law checks a project against a catalog — where each thing lives,
what it is called, what it may import, how a class is laid out — fixes what it can, and runs as an agent writes: after
every edit the fast check of that file, at the end of every turn the whole project.

</div>

<div class="rx-grid" markdown>

<div markdown>
### One binary, in Rust
Its own engines read the tree, a module's shape and the import graph in milliseconds a file; ruff, ty and tach run
behind it where a rule asks them, under e-law's ids, levels and exceptions.
</div>

<div markdown>
### Rules are data
A catalog is YAML: each rule with its message, scope, severity, fix and the cases that prove it — `law test` runs them.
`eager` ships built in for Python, `rust/eager` for Rust; any other installs as a package.
</div>

<div markdown>
### Made for agents
`law hooks install` wires Claude Code and OpenCode: an error goes back to the model, which fixes it before it moves on;
a warning never blocks.
</div>

<div markdown>
### Strict, or gentle at first
Every rule's level is the project's to set, as ty does it (`[tool.law.rules]`); an adoption softens until a day;
`per-file-ignores` as ruff spells them.
</div>

</div>

```bash
uv tool install 'e-law[python]'
law check
```
