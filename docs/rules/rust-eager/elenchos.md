# ELENCHOS

The `rust/eager` rules whose own set is ELENCHOS.

### `symbolon.no-unfinished`

no `todo!()` or `unimplemented!()`: production from line one — an unfinished path is a typed error or it is not shipped

| | |
|---|---|
| Law | 11 · Grounded |
| Sets | ELENCHOS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — what the path does is the author's to write |

=== "Passes"

    ```rust
    fn run() -> u8 { 1 }
    ```

=== "Breaks"

    **Case 1**
    ```rust
    fn run() -> u8 { todo!() }
    ```

    **Case 2**
    ```rust
    fn run() -> u8 { unimplemented!("later") }
    ```

