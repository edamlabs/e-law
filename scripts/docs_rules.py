"""docs_rules: the rule reference written from the catalogs themselves, one page per set — what each rule says, how
hard it blocks, how it fixes, and the cases that prove it. Deterministic: the same catalogs write the same pages.

Run by `make docs`: `python scripts/docs_rules.py <law> <docs-dir>`.
"""

import json
import subprocess
import sys
from pathlib import Path

CATALOGS = (("eager", "python", "eager"), ("rust/eager", "rust", "rust-eager"))
FENCE = "```"


def rules(law: str, catalog: str) -> list[dict]:
    """The rules of a catalog, as `law rule --output-format json` gives them."""
    out = subprocess.run(
        [law, "rule", "--catalog", catalog, "--output-format", "json"],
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


def cases(items: list, language: str) -> str:
    """Every case of a list: a snippet, a snippet with its path, or a tree of files."""
    parts = []
    for number, item in enumerate(items, 1):
        label = f"**Case {number}**\n" if len(items) > 1 else ""
        match item:
            case str():
                parts.append(label + block(item, language))
            case {"files": files}:
                parts.append(label + "\n".join(block(code, language, path) for path, code in files.items()))
            case {"code": code, **rest}:
                parts.append(label + block(code, language, rest.get("path")))
    return "\n".join(parts)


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
    valid, invalid = rule["cases"].get("valid", []), rule["cases"].get("invalid", [])
    fixed = rule["cases"].get("fixed", [])
    if valid:
        lines += ['=== "Passes"\n', indent(cases(valid, language))]
    if invalid:
        lines += ['=== "Breaks"\n', indent(cases(invalid, language))]
    if fixed:
        befores = [{"code": case["code"]} if "code" in case else {"files": case["files"]} for case in fixed]
        afters = [{"code": case["expect"]} if isinstance(case["expect"], str) else {"files": case["expect"]} for case in fixed]
        lines += ['=== "Fixed — before"\n', indent(cases(befores, language))]
        lines += ['=== "Fixed — after"\n', indent(cases(afters, language))]
    return "\n".join(lines) + "\n"


def indent(text: str) -> str:
    """A tab's body, indented under its title."""
    return "\n".join(f"    {line}" if line else "" for line in text.splitlines()) + "\n"


def write(law: str, docs: Path) -> None:
    """One page per set of each catalog, and an index of them."""
    for catalog, language, folder in CATALOGS:
        found = rules(law, catalog)
        target = docs / "rules" / folder
        target.mkdir(parents=True, exist_ok=True)
        grouped: dict[str, list[dict]] = {}
        for rule in found:
            grouped.setdefault(sets(rule)[0], []).append(rule)
        index = [f"# `{catalog}`\n", f"{len(found)} rules over {len(grouped)} sets, every one proved by its cases.\n"]
        index += ["| Set | Rules |", "|---|---:|"]
        for name in sorted(grouped):
            page = f"{name.lower()}.md"
            index.append(f"| [{name}]({page}) | {len(grouped[name])} |")
            body = [f"# {name}\n", f"The `{catalog}` rules whose own set is {name}.\n"]
            body += [card(rule, language) for rule in sorted(grouped[name], key=lambda rule: rule["id"])]
            (target / page).write_text("\n".join(body))
        (target / "index.md").write_text("\n".join(index) + "\n")


if __name__ == "__main__":
    law = sys.argv[1]
    write(str(Path(law).resolve()) if "/" in law else law, Path(sys.argv[2]))
