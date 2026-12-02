# SYMBOLON

The `rust/eager` rules whose own set is SYMBOLON.

### `symbolon.no-unsafe`

no `unsafe` block: a contract the compiler cannot prove is no contract; a crate that truly needs one isolates it behind a safe API and licenses it in the exceptions registry, with its reason

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — the safe form of the operation is the author's design |

=== "Passes"

    ```rust
    fn run(v: &[u8]) -> Option<&u8> { v.first() }
    ```

=== "Breaks"

    ```rust
    fn run(p: *const u8) -> u8 { unsafe { *p } }
    ```


### `symbolon.no-unwrap`

no `.unwrap()` or `.expect()` outside the tests: a failure is a typed error the caller handles (`?`, `ok_or`, `map_err`), never a panic hidden in a value

| | |
|---|---|
| Law | 13 · Grounded |
| Sets | SYMBOLON |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which error the failure becomes, and who handles it, is the author's design |

=== "Passes"

    **Case 1**
    ```rust
    fn run(x: Option<u8>) -> Result<u8, Error> { x.ok_or(Error::Missing) }
    ```

    **Case 2**
    ```rust title="crates/a/tests/case.rs"
    fn case() { Some(1).unwrap(); }
    ```

    **Case 3**
    ```rust
    #[cfg(test)]
    mod tests {
        #[test]
        fn case() { Some(1).unwrap(); }
    }
    ```

    **Case 4**
    ```rust
    #[cfg(test)]
    #[allow(clippy::needless_pass_by_value)]
    mod tests {
        #[test]
        fn case() { Some(1).unwrap(); }
    }
    ```

=== "Breaks"

    **Case 1**
    ```rust
    fn run(x: Option<u8>) -> u8 { x.unwrap() }
    ```

    **Case 2**
    ```rust
    mod engine {
        fn run(x: Option<u8>) -> u8 { x.unwrap() }
    }
    ```

    **Case 3**
    ```rust
    fn run(x: Result<u8, E>) -> u8 { x.expect("a value") }
    ```

    **Case 4**
    ```rust
    #[cfg(test)]
    fn helper() {}

    #[allow(dead_code)]
    mod engine {
        fn run(x: Option<u8>) -> u8 { x.unwrap() }
    }
    ```

