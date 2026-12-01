# METRON

The `eager` rules whose own set is METRON.

### `metron.membership-in-loop`

membership in a list inside a loop is O(n) per test, O(n²) overall: a set (or dict) answers in O(1)

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the set replaces the list where it is built, and every other reader of the list changes with it |

=== "Passes"

    **Case 1**
    ```python
    def run(items):
        seen = set()
        for n in items:
            if n not in seen:
                seen.add(n)
    ```

    **Case 2**
    ```python
    def run(items, allowed):
        for n in items:
            if n in allowed:
                pass
    ```

    **Case 3**
    ```python
    def run(items):
        for n in items:
            names = list(n)
            if 'x' not in names:
                names.append('x')
    ```

=== "Breaks"

    **Case 1**
    ```python
    def run(items, seen: list[int]):
        for n in items:
            if n in seen:
                pass
    ```

    **Case 2**
    ```python
    def run(items):
        seen: list[int] = []
        for n in items:
            if n in seen:
                pass
    ```

    **Case 3**
    ```python
    def run(items):
        seen = list(items)
        for n in items:
            if n in seen:
                pass
    ```

    **Case 4**
    ```python
    def run(items):
        seen = []
        for n in items:
            if n not in seen:
                seen.append(n)
    ```

    **Case 5**
    ```python
    def run(items, other):
        seen = []
        return [n for n in items if n in seen]
    ```


### `metron.no-len-of-list`

len(list(x)) builds a list to count it: `len(x)` when x is sized, else `sum(1 for _ in x)`

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — whether the argument is sized (`len(x)`) or a stream (`sum(1 for _ in x)`) is its type, which the syntax does not show |

=== "Passes"

    **Case 1**
    ```python
    count = len(items)
    ```

    **Case 2**
    ```python
    count = sum(1 for _ in stream)
    ```

    **Case 3**
    ```python
    rows = list(stream)
    count = len(rows)
    ```

    **Case 4**
    ```python
    async def run(stream):
        return len([row async for row in stream])
    ```

=== "Breaks"

    **Case 1**
    ```python
    count = len(list(stream))
    ```

    **Case 2**
    ```python
    count = len([item for item in stream if item])
    ```


### `metron.no-list-for-first`

list(...)[0] builds the whole list to read its head: `next(iter(...))` reads one item

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    head = next(iter(items))
    ```

    **Case 2**
    ```python
    head = items[0]
    ```

=== "Breaks"

    **Case 1**
    ```python
    head = list(items)[0]
    ```

    **Case 2**
    ```python
    head = [item for item in items][0]
    ```

=== "Fixed — before"

    ```python
    head = list(items)[0]
    ```

=== "Fixed — after"

    ```python
    head = next(iter(items))
    ```


### `metron.no-pop-front`

pop(0) is O(n) on a list: a FIFO is a collections.deque and popleft

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the deque replaces the list where it is built, and every other reader of the list changes with it |

=== "Passes"

    **Case 1**
    ```python
    item = queue.popleft()
    ```

    **Case 2**
    ```python
    item = stack.pop()
    ```

    **Case 3**
    ```python
    item = batch.pop(index)
    ```

=== "Breaks"

    **Case 1**
    ```python
    item = queue.pop(0)
    ```

    **Case 2**
    ```python
    while queue:
        node = queue.pop(0)
    ```


### `metron.no-quadratic-sum`

sum(...) over lists copies the accumulator at every step, O(n²): `itertools.chain.from_iterable(...)`

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | none — ruff's fix inserts two imports at one offset, which the fixer refuses as overlapping edits: the rewrite is by hand |

=== "Passes"

    **Case 1**
    ```python
    import itertools

    flat = list(itertools.chain.from_iterable(groups))
    ```

    **Case 2**
    ```python
    total = sum(sizes)
    ```

=== "Breaks"

    ```python
    flat = sum(groups, [])
    ```


### `metron.no-sorted-extremum`

sorted(...)[0] or [-1] sorts n items to read one: `min(...)` or `max(...)` is one pass and no copy

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `ruff` |
| Fix | `unsafe` |

=== "Passes"

    **Case 1**
    ```python
    lowest = min(items)
    highest = max(items, key=len)
    ```

    **Case 2**
    ```python
    ranked = sorted(items)
    ```

=== "Breaks"

    **Case 1**
    ```python
    lowest = sorted(items)[0]
    ```

    **Case 2**
    ```python
    highest = sorted(items, key=len)[-1]
    ```

=== "Fixed — before"

    **Case 1**
    ```python
    lowest = sorted(items)[0]
    ```

    **Case 2**
    ```python
    highest = sorted(items)[-1]
    ```

=== "Fixed — after"

    **Case 1**
    ```python
    lowest = min(items)
    ```

    **Case 2**
    ```python
    highest = max(items)
    ```


### `metron.no-str-accumulator`

`+=` of a string or list literal in a loop copies the accumulator at every pass, O(n²): collect the parts and join or extend once

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the parts go into a list that is joined or extended once after the loop, which restructures the loop |

=== "Passes"

    **Case 1**
    ```python
    out = ''
    out += 'a'
    ```

    **Case 2**
    ```python
    for n in items:
        out = ''
        out += 'a'
    ```

    **Case 3**
    ```python
    for n in items:
        if n:
            out += 'a'
            break
    ```

    **Case 4**
    ```python
    total = 0
    for n in items:
        total += n
    ```

    **Case 5**
    ```python
    parts = []
    for n in items:
        parts.append(str(n))
    out = ''.join(parts)
    ```

=== "Breaks"

    **Case 1**
    ```python
    out = ''
    for n in items:
        out += f'{n},'
    ```

    **Case 2**
    ```python
    out = ''
    for n in items:
        out += 'x'
    ```

    **Case 3**
    ```python
    rows = []
    while more():
        rows += [next_row()]
    ```


### `metron.regex-boundary-run`

a regex that opens on `\b` and then a quantified class holding non-word characters (`\b[\w.+-]+@`) backtracks quadratically on a long run of those characters: every start inside the run is a word boundary again (1.3 s on 32 kB of dots); anchor the start with a lookbehind on the same class, `(?<![\w.+-])[\w.+-]+@`, linear

| | |
|---|---|
| Law | 2 · Economical |
| Sets | METRON |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the lookbehind repeats the class the author wrote, and whether the boundary meant more than the class is theirs to say |

=== "Passes"

    **Case 1**
    ```python
    EMAIL = r'(?<![\w.+-])[\w.+-]+@[\w-]+\.[\w.-]+'
    ```

    **Case 2**
    ```python
    WORD = r'\b\w+\b'
    ```

    **Case 3**
    ```python
    IBAN = r'\b[A-Z]{2}\d{2}(?:[ ]?[A-Z0-9]{4}){2,7}\b'
    ```

=== "Breaks"

    **Case 1**
    ```python
    EMAIL = r'\b[\w.+-]+@[\w-]+\.[\w.-]+'
    ```

    **Case 2**
    ```python
    HANDLE = r'\b[\w-]+@\w+'
    ```

