"""docs_rules: the rule reference written from the catalogs themselves, one page per set — what each rule says, how
hard it blocks, how it fixes, and the cases that prove it. Deterministic: the same catalogs write the same pages.

Run by `make docs`: `python scripts/docs_rules.py <law> <docs-dir>`.
"""

import json
import subprocess
import sys
from itertools import groupby
from pathlib import Path
from typing import Final

### e-law carries no catalog since 0.13.0: each base is read from its directory in this repo, by absolute path.
BASES: Final[Path] = Path(__file__).resolve().parent.parent / "catalog"
CATALOGS: Final[tuple[tuple[str, str, str], ...]] = (("eager", "python", "eager"), ("rust/eager", "rust", "rust-eager"))
FENCE: Final[str] = "```"
TABS: Final[tuple[tuple[str, str], ...]] = (("valid", "Passes"), ("invalid", "Breaks"))


def rules(law: str, language: str) -> list[dict]:
    """The rules of a catalog, as `law rule --output-format json` gives them."""
    out = subprocess.run(
        [law, "rule", "--catalog", str(BASES / language / "eager"), "--output-format", "json"],
        check=True,
        capture_output=True,
        text=True,
        cwd="/",
    )
    return json.loads(out.stdout)


def sets(rule: dict) -> list[str]:
    """The sets a rule carries, its own first."""
    value = rule.get("tags", {}).get("set", "NONE")
    return value if isinstance(value, list) else [value]


def block(code: str, language: str, path: str | None = None) -> str:
    """One case as a fenced block, titled by its path when it has one."""
    title = f' title="{path}"' if path else ""
    return f"{FENCE}{language}{title}\n{code.rstrip()}\n{FENCE}\n"


def case(item: str | dict, language: str) -> str:
    """One case: a snippet, a snippet with its path, or a tree of files."""
    match item:
        case str():
            return block(item, language)
        case {"files": files}:
            return "\n".join(block(code, language, path) for path, code in files.items())
        case {"code": code, **rest}:
            return block(code, language, rest.get("path"))
        case _:
            return ""


def cases(items: list, language: str) -> str:
    """Every case of a list, each labelled by its number when there are several."""
    return "\n".join(
        (f"**Case {number}**\n" if len(items) > 1 else "") + case(item, language) for number, item in enumerate(items, 1)
    )


def fix(rule: dict) -> str:
    """How a rule fixes: its safety, or why it does not."""
    match rule.get("fix", {}):
        case {"safety": "none", "reason": reason}:
            return f"none — {reason}"
        case {"safety": safety}:
            return f"`{safety}`"
        case _:
            return "none"


def card(rule: dict, language: str) -> str:
    """One rule: its message, its tags, its engine, its fix, its cases."""
    tags = rule.get("tags", {})
    engine = rule.get("check", {}).get("engine", "?")
    lines = [
        f"### `{rule['id']}`\n",
        f"{rule['message']}\n",
        "| | |",
        "|---|---|",
        f"| Law | {tags.get('law', '—')} · {tags.get('principle', '—')} |",
        f"| Sets | {', '.join(sets(rule))} |",
        f"| Severity | `{rule.get('severity', 'error')}` |",
        f"| Engine | `{engine}` |",
        f"| Fix | {fix(rule)} |",
        "",
    ]
    fixed = rule["cases"].get("fixed", [])
    befores = [{"code": item["code"]} if "code" in item else {"files": item["files"]} for item in fixed]
    afters = [{"code": item["expect"]} if isinstance(item["expect"], str) else {"files": item["expect"]} for item in fixed]
    tabs = [(title, rule["cases"].get(key, [])) for key, title in TABS]
    tabs += [("Fixed — before", befores), ("Fixed — after", afters)]
    lines += [part for title, items in tabs if items for part in (f'=== "{title}"\n', indent(cases(items, language)))]
    return "\n".join(lines) + "\n"


def indent(text: str) -> str:
    """A tab's body, indented under its title."""
    return "\n".join(f"    {line}" if line else "" for line in text.splitlines()) + "\n"


def pages(law: str, catalog: str, language: str) -> dict[str, str]:
    """A catalog's pages by file name: one per set, and the index of them."""
    found = rules(law, language)
    ordered = sorted(found, key=lambda rule: (sets(rule)[0], rule["id"]))
    grouped = {name: list(members) for name, members in groupby(ordered, key=lambda rule: sets(rule)[0])}
    head = [f"# `{catalog}`\n", f"{len(found)} rules over {len(grouped)} sets, every one proved by its cases.\n"]
    rows = [f"| [{name}]({name.lower()}.md) | {len(members)} |" for name, members in grouped.items()]
    bodies = {
        f"{name.lower()}.md": "\n".join(
            [f"# {name}\n", f"The `{catalog}` rules whose own set is {name}.\n", *(card(rule, language) for rule in members)]
        )
        for name, members in grouped.items()
    }
    return bodies | {"index.md": "\n".join([*head, "| Set | Rules |", "|---|---:|", *rows]) + "\n"}


def write(law: str, docs: Path) -> None:
    """One page per set of each catalog, and an index of them."""
    written = [
        (docs / "rules" / folder / name, text)
        for catalog, language, folder in CATALOGS
        for name, text in pages(law, catalog, language).items()
    ]
    {path.parent.mkdir(parents=True, exist_ok=True) for path, _ in written}
    [path.write_text(text) for path, text in written]


if __name__ == "__main__":
    law = sys.argv[1]
    write(str(Path(law).resolve()) if "/" in law else law, Path(sys.argv[2]))
