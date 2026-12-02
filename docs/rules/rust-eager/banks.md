# BANKS

The `rust/eager` rules whose own set is BANKS.

### `banks.no-print-macro`

no `println!`, `print!`, `eprintln!`, `eprint!` or `dbg!` in library code: an event goes through the logger (`tracing`), and a binary's output through its writer, handled

| | |
|---|---|
| Law | 16 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — whether it is an event for the logger or the program's output is the author's to say |

=== "Passes"

    **Case 1**
    ```rust
    fn run(out: &mut dyn std::io::Write) -> std::io::Result<()> { writeln!(out, "done") }
    ```

    **Case 2**
    ```rust title="crates/a/src/main.rs"
    fn main() { println!("done"); }
    ```

    **Case 3**
    ```rust title="crates/a/src/bin/tool.rs"
    fn main() { eprintln!("done"); }
    ```

    **Case 4**
    ```rust title="crates/a/build.rs"
    fn main() { println!("cargo:rerun-if-changed=build.rs"); }
    ```

=== "Breaks"

    **Case 1**
    ```rust
    fn run() { println!("done"); }
    ```

    **Case 2**
    ```rust
    fn run(x: u8) -> u8 { dbg!(x) }
    ```

