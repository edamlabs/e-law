# OST

The `rust/eager` rules whose own set is OST.

### `ost.doc-comment-only`

comments are banned but the doc comments (`///`, `//!`) that say what an item is: a `//` line explaining code is code not yet clear

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `warning` |
| Engine | `pattern` |
| Fix | none — the clearer code, or the doc comment, is the author's to write |

=== "Passes"

    **Case 1**
    ```rust
    /// The sink of a run.
    pub struct Sink;
    ```

    **Case 2**
    ```rust
    //! The engine.
    ```

=== "Breaks"

    ```rust
    // the sink
    pub struct Sink;
    ```


### `ost.drawer-module`

`common`, `utils`, `helpers` and `misc` are drawers: what two or more modules share lives in `shared`, what one reads moves beside it

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — whether two or more modules read it is read from its users |

=== "Passes"

    ```rust title="crates/a/src/shared.rs"
    pub struct Span;
    ```

=== "Breaks"

    ```rust title="crates/a/src/utils.rs"
    pub fn run() {}
    ```


### `ost.no-mod-rs`

no `mod.rs`: a module with children is `a.rs` beside `a/`, so a file's name is its module's

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `tree` |
| Fix | none — the move renames the file and its parent's `mod` line, which only the crate's layout shows |

=== "Passes"

    ```rust title="crates/a/src/engine/sink.rs"
    pub struct Sink;
    ```

    ```rust title="crates/a/src/engine.rs"
    pub mod sink;
    ```

=== "Breaks"

    ```rust title="crates/a/src/engine/mod.rs"
    pub mod sink;
    ```

    ```rust title="crates/a/src/engine/sink.rs"
    pub struct Sink;
    ```


### `ost.no-super-path`

paths are absolute from the crate: `use crate::a::b`, never `use super::` — the path is the name, read the same from every module

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the absolute path is the module's place in the crate, which a single file does not show |

=== "Passes"

    **Case 1**
    ```rust
    use crate::engine::Sink;
    ```

    **Case 2**
    ```rust
    use std::path::Path;
    ```

=== "Breaks"

    **Case 1**
    ```rust
    use super::Sink;
    ```

    **Case 2**
    ```rust
    pub(crate) use super::engine::Sink;
    ```

