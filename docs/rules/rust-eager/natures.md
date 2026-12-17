# NATURES

The `rust/eager` rules whose own set is NATURES.

### `natures.crate-imports`

a module of a crate the project's layout names reads only the modules its row of the layout's import table lets it — `imports` of `[layout.<name>]` in `law.toml` — by `use crate::<module>`; `*` lets a module read all, and a module with no row is not judged: layers look only down, and a new edge is a decision of the table, written there first

| | |
|---|---|
| Law | 23 · Rooted |
| Sets | NATURES |
| Severity | `error` |
| Engine | `layout` |
| Fix | none — whether the edge joins the table, or the shared value moves to a module both may read, is the author's to say |

=== "Passes"

    **Case 1**
    ```rust title="crates/domains/code/src/facts.rs"
    use std::path::Path;
    use serde::Serialize;
    ```

    **Case 2**
    ```rust title="crates/domains/code/src/facts/node.rs"
    use crate::facts::Kind;
    use self::Other;
    ```

    **Case 3**
    ```rust title="crates/domains/code/src/adapters/rust.rs"
    use crate::facts::Fact;
    use crate::bank::rust::FN;
    use crate::adapters::Adapter;
    ```

    **Case 4**
    ```rust title="crates/domains/code/src/adapters/rust.rs"
    use crate::{adapters::Adapter, bank::rust, facts::Fact};
    ```

    **Case 5**
    ```rust title="crates/domains/code/src/engine.rs"
    use crate::model::Model;
    use crate::view::View;
    use crate::rules::Rule;
    ```

    **Case 6**
    ```rust title="crates/domains/code/src/lib.rs"
    pub use crate::model::Model;
    ```

    **Case 7**
    ```rust title="crates/domains/code/src/model.rs"
    use crate::Model;
    use crate::other::Thing;
    ```

    **Case 8**
    ```rust title="crates/core/src/facts.rs"
    use crate::model::Model;
    ```

=== "Breaks"

    **Case 1**
    ```rust title="crates/domains/code/src/facts.rs"
    use crate::model::Model;
    ```

    **Case 2**
    ```rust title="crates/domains/code/src/adapters/java.rs"
    use crate::model::Model;
    ```

    **Case 3**
    ```rust title="crates/domains/code/src/adapters/java.rs"
    use crate::{facts::Fact, model::Model};
    ```

    **Case 4**
    ```rust title="crates/domains/code/src/view.rs"
    pub(crate) use crate::facts::{Fact as F};
    ```

    **Case 5**
    ```rust title="crates/domains/code/src/view.rs"
    use crate::model::*;
    ```

    **Case 6**
    ```rust title="crates/domains/code/src/bank.rs"
    use crate::{self, rules::Rule};
    ```

