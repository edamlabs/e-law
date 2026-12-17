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


### `stratify.bank-parts`

a bank holds one entity's literals a module: several inline `mod` blocks in one `bank.rs` are `bank.rs` beside a `bank/` folder of `bank/<entity>.rs`, each entity's literals in a file of its own

| | |
|---|---|
| Law | 26 · Expressive |
| Sets | BANKS |
| Severity | `error` |
| Engine | `pattern` |
| Fix | none — which module is which entity's, and what each part shares, is the author's to say |

=== "Passes"

    **Case 1**
    ```rust title="crates/a/src/bank.rs"
    pub mod go;
    pub mod rust;
    ```

    **Case 2**
    ```rust title="crates/a/src/bank.rs"
    pub mod go {
        pub const FUNCTION: &str = "function_declaration";
    }
    ```

    **Case 3**
    ```rust title="crates/a/src/bank.rs"
    pub mod go;
    pub mod rust {
        pub const FN: &str = "function_item";
    }
    ```

    **Case 4**
    ```rust title="crates/a/src/bank/go.rs"
    pub mod kind {
        pub const FUNCTION: &str = "function_declaration";
    }

    pub mod field {
        pub const NAME: &str = "name";
    }
    ```

=== "Breaks"

    **Case 1**
    ```rust title="crates/a/src/bank.rs"
    pub mod go {
        pub const FUNCTION: &str = "function_declaration";
    }

    pub mod rust {
        pub const FN: &str = "function_item";
    }
    ```

    **Case 2**
    ```rust title="crates/a/src/bank.rs"
    pub mod go;

    pub mod rust {
        pub const FN: &str = "function_item";
    }

    mod java {
        pub const CLASS: &str = "class_declaration";
    }
    ```

