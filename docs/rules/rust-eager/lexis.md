# LEXIS

The `rust/eager` rules whose own set is LEXIS.

### `lexis.no-else-if`

no `if … else if` chain: a decision table is a `match` (on a value, a tuple of conditions, or a guard), never a ladder of branches

| | |
|---|---|
| Law | 5 · Expressive |
| Sets | LEXIS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the match arms and their order are the author's to write |

=== "Passes"

    **Case 1**
    ```rust
    fn run(x: u8) -> u8 { match x { 0 => 1, _ => 2 } }
    ```

    **Case 2**
    ```rust
    fn run(x: bool) -> u8 { if x { 1 } else { 2 } }
    ```

=== "Breaks"

    ```rust
    fn run(x: u8) -> u8 { if x == 0 { 1 } else if x == 1 { 2 } else { 3 } }
    ```

