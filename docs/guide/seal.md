# Sealing the exceptions

An exception is a licence to break the law. The seal makes the owner the only one who can write one: the exceptions and
the count of inline pragmas are signed with an SSH key, and `law check` refuses a tree whose signature does not hold.

## Configure

```toml
[tool.law.seal]                        # [seal] in law.toml
signers = ".law/allowed_signers"       # an OpenSSH allowed_signers file: who may sign
signature = ".law/exceptions.sig"      # the signature, as ssh-keygen writes it
namespace = "law-exceptions"           # optional, this is the default
```

Both paths are from the project root. With no `seal`, nothing is checked. `allowed_signers` is read as `ssh-keygen`
reads it for the keys of the namespace (`namespaces="…"` is honoured; an entry with any other option is ignored, never
half obeyed). Keys: ed25519.

## Sign

```bash
law seal canonical | ssh-keygen -Y sign -f ~/.ssh/id_damien -n law-exceptions > .law/exceptions.sig
```

`law seal canonical` prints the text that is signed; `ssh-keygen -Y sign` reads it on stdin and writes an armored
signature (`-----BEGIN SSH SIGNATURE-----`) on stdout. `-n` is the configured namespace. To check without a full run:

```bash
law seal verify      # prints `sealed` and exits 0, or says why on stderr and exits 1
```

## The canonical text

```text
law-exceptions/1
exception approved="damien" expires=null path="src/pkg/a.py" reach="file" reason="legacy" rule="t.elif" symbol=null
exception approved="damien" expires=null path="src/pkg/b.py" reach="pragma" reason="kept" rule="t.elif" symbol=null
entity class="VaultEngine"
entity folder="src/pkg/engines/vault"
pragma count=2 path="src/pkg/b.py" rule="t.elif"
```

- One `exception` line per entry (inline and from a separate exceptions file), every field, named, in alphabetical order,
  strings quoted and escaped as JSON, an absent field `null`; the lines sorted.
- Then one `entity` line per entry of the registry (`[entities]`, `[tool.law.entities]` in `pyproject.toml`): the classes,
  then the folders, each sorted. A project with no registry has none, and its text is the same as before the registry
  existed. `natures.entity-declared` finds every entity the registry lacks and every entry that names none; `law entities
  init` prints the registry as the project stands.
- Then one `pragma` line per file and rule: how many inline pragmas (`law: ignore`, `noqa`, `ty: ignore`, `tach-ignore`)
  name that rule there, sorted by path then rule; a pragma naming no rule counts under `*`. Counted over the configured
  roots.
- Line numbers never enter it: moving a pragma inside its file changes nothing. A new, edited or removed entry, reason
  or approver, a new or removed entity, a new or removed pragma, or a pragma moved to another file changes it, and the signature stops verifying.

## The rule

`law.exception-sealed` (error), reported at the configuration file on a whole run, when `seal` is set and the signature
is missing, is not an SSH signature, is of another namespace, was made by a key no allowed signer holds, or does not
verify for the current text (the exceptions or pragmas changed since). Each message says that only the owner re-signs and
gives the command above. No level, adoption or `per-file-ignores` of the configuration softens it.

!!! warning
    The seal covers the exceptions and the pragmas, not its own configuration: deleting `[tool.law.seal]` turns the rule
    off. Keep the configuration and `.law/` under review (CODEOWNERS), and run `law seal verify` where a missing section
    must fail.
