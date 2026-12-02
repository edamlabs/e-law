# OST

The `rust/eager` rules whose own set is OST.

### `ost.doc-comment-only`

comments are banned but the doc comments (`///`, `//!`) that say what an item is, and the house's three forms carried into `//` — `// ##### SECTION #####`, a bare `// #####…` rule, one `// ### reason` line: any other `//` line explaining code is code not yet clear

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

    **Case 3**
    ```rust
    // ##### PRIVATE #####
    pub struct Sink;
    ```

    **Case 4**
    ```rust
    pub struct Sink;
    // ############################################################
    pub struct Span;
    ```

    **Case 5**
    ```rust
    fn run() {
        // ### The sink is flushed first because the writer buffers.
        flush();
    }
    ```

=== "Breaks"

    **Case 1**
    ```rust
    // the sink
    pub struct Sink;
    ```

    **Case 2**
    ```rust
    // ## two hashes is no form
    pub struct Sink;
    ```

    **Case 3**
    ```rust
    // ###no space after the hashes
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

    **Case 3**
    ```rust
    #[cfg(test)]
    mod tests {
        use super::*;
    }
    ```

    **Case 4**
    ```rust
    #[cfg(test)]
    #[allow(unused_imports)]
    mod tests {
        use super::*;
    }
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

    **Case 3**
    ```rust
    mod engine {
        use super::Sink;
    }
    ```

    **Case 4**
    ```rust
    #[cfg(test)]
    fn helper() {}

    #[allow(dead_code)]
    mod engine {
        use super::Sink;
    }
    ```

