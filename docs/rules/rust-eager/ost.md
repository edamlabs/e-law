# OST

The `rust/eager` rules whose own set is OST.

### `ost.crate-modules`

a crate the project's layout names holds only the top-level modules the layout declares — `modules` of `[layout.<name>]` in `law.toml` — each `x.rs` and/or `x/`: a module the layout lacks is a decision of the layout, written there first

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `layout` |
| Fix | none — whether the module joins the layout or its contents belong to one the layout declares is the author's to say |

=== "Passes"

    **Case 1**
    ```rust title="crates/domains/code/src/engine.rs"
    pub struct Engine;
    ```

    **Case 2**
    ```rust title="crates/domains/code/src/lib.rs"
    pub mod engine;
    ```

    **Case 3**
    ```rust title="crates/domains/code/src/adapters/rust.rs"
    pub struct Rust;
    ```

    **Case 4**
    ```rust title="crates/core/src/anything.rs"
    pub struct Anything;
    ```

    **Case 5**
    ```rust title="crates/domains/code/tests/anything.rs"
    fn run() {}
    ```

=== "Breaks"

    **Case 1**
    ```rust title="crates/domains/code/src/strategy.rs"
    pub struct Strategy;
    ```

    **Case 2**
    ```rust title="crates/domains/code/src/strategy/mod.rs"
    pub struct Strategy;
    ```


### `ost.crate-required`

every crate a project's layout names has the modules its layout requires — `required` of `[layout.<name>]` in `law.toml` — each `x.rs` or `x/mod.rs` in `src/`: a new crate starts with the standard's modules, whatever it holds

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `layout` |
| Fix | none — what the missing module holds is the author's to say |

=== "Passes"

    **Case 1**
    ```rust title="crates/domains/code/Cargo.toml"
    [package]
    name = "x-code"
    ```

    ```rust title="crates/domains/code/src/facts.rs"
    pub struct Fact;
    ```

    ```rust title="crates/domains/code/src/lib.rs"
    pub mod facts;
    ```

    **Case 2**
    ```rust title="crates/domains/code/Cargo.toml"
    [package]
    name = "x-code"
    ```

    ```rust title="crates/domains/code/src/facts/mod.rs"
    pub struct Fact;
    ```

    ```rust title="crates/domains/code/src/lib.rs"
    pub mod facts;
    ```

    **Case 3**
    ```rust title="crates/core/Cargo.toml"
    [package]
    name = "x-core"
    ```

    ```rust title="crates/core/src/lib.rs"

    ```

=== "Breaks"

    **Case 1**
    ```rust title="crates/domains/code/Cargo.toml"
    [package]
    name = "x-code"
    ```

    ```rust title="crates/domains/code/src/lib.rs"
    pub mod facts;
    ```

    **Case 2**
    ```rust title="crates/domains/new/Cargo.toml"
    [package]
    name = "x-new"
    ```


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


### `stratify.crate-module-lines`

no module under a crate's `src/` is past 500 lines: past its measure it is `<name>.rs` beside a `<name>/` folder of its parts, each a module of its own (never `mod.rs`); tests, benches, examples and `build.rs` are no module of the crate

| | |
|---|---|
| Law | 1 · Rooted |
| Sets | OST |
| Severity | `error` |
| Engine | `metric` |
| Fix | none — where the module splits, and which part keeps its name, is the author's to say |

=== "Passes"

    **Case 1**
    ```rust title="crates/a/src/engine.rs"
    pub struct Sink;
    ```

    **Case 2**
    ```rust title="crates/a/src/engine.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    ```

    **Case 3**
    ```rust title="crates/a/src/engine.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    // a plain comment

    // ### a reason
    ```

    **Case 4**
    ```rust title="crates/a/tests/engine.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    const X500: u8 = 1;
    ```

    **Case 5**
    ```rust title="crates/a/build.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    const X500: u8 = 1;
    ```

=== "Breaks"

    **Case 1**
    ```rust title="crates/a/src/engine.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    const X500: u8 = 1;
    ```

    **Case 2**
    ```rust title="src/engine/sink.rs"
    const X0: u8 = 1;
    const X1: u8 = 1;
    const X2: u8 = 1;
    const X3: u8 = 1;
    const X4: u8 = 1;
    const X5: u8 = 1;
    const X6: u8 = 1;
    const X7: u8 = 1;
    const X8: u8 = 1;
    const X9: u8 = 1;
    const X10: u8 = 1;
    const X11: u8 = 1;
    const X12: u8 = 1;
    const X13: u8 = 1;
    const X14: u8 = 1;
    const X15: u8 = 1;
    const X16: u8 = 1;
    const X17: u8 = 1;
    const X18: u8 = 1;
    const X19: u8 = 1;
    const X20: u8 = 1;
    const X21: u8 = 1;
    const X22: u8 = 1;
    const X23: u8 = 1;
    const X24: u8 = 1;
    const X25: u8 = 1;
    const X26: u8 = 1;
    const X27: u8 = 1;
    const X28: u8 = 1;
    const X29: u8 = 1;
    const X30: u8 = 1;
    const X31: u8 = 1;
    const X32: u8 = 1;
    const X33: u8 = 1;
    const X34: u8 = 1;
    const X35: u8 = 1;
    const X36: u8 = 1;
    const X37: u8 = 1;
    const X38: u8 = 1;
    const X39: u8 = 1;
    const X40: u8 = 1;
    const X41: u8 = 1;
    const X42: u8 = 1;
    const X43: u8 = 1;
    const X44: u8 = 1;
    const X45: u8 = 1;
    const X46: u8 = 1;
    const X47: u8 = 1;
    const X48: u8 = 1;
    const X49: u8 = 1;
    const X50: u8 = 1;
    const X51: u8 = 1;
    const X52: u8 = 1;
    const X53: u8 = 1;
    const X54: u8 = 1;
    const X55: u8 = 1;
    const X56: u8 = 1;
    const X57: u8 = 1;
    const X58: u8 = 1;
    const X59: u8 = 1;
    const X60: u8 = 1;
    const X61: u8 = 1;
    const X62: u8 = 1;
    const X63: u8 = 1;
    const X64: u8 = 1;
    const X65: u8 = 1;
    const X66: u8 = 1;
    const X67: u8 = 1;
    const X68: u8 = 1;
    const X69: u8 = 1;
    const X70: u8 = 1;
    const X71: u8 = 1;
    const X72: u8 = 1;
    const X73: u8 = 1;
    const X74: u8 = 1;
    const X75: u8 = 1;
    const X76: u8 = 1;
    const X77: u8 = 1;
    const X78: u8 = 1;
    const X79: u8 = 1;
    const X80: u8 = 1;
    const X81: u8 = 1;
    const X82: u8 = 1;
    const X83: u8 = 1;
    const X84: u8 = 1;
    const X85: u8 = 1;
    const X86: u8 = 1;
    const X87: u8 = 1;
    const X88: u8 = 1;
    const X89: u8 = 1;
    const X90: u8 = 1;
    const X91: u8 = 1;
    const X92: u8 = 1;
    const X93: u8 = 1;
    const X94: u8 = 1;
    const X95: u8 = 1;
    const X96: u8 = 1;
    const X97: u8 = 1;
    const X98: u8 = 1;
    const X99: u8 = 1;
    const X100: u8 = 1;
    const X101: u8 = 1;
    const X102: u8 = 1;
    const X103: u8 = 1;
    const X104: u8 = 1;
    const X105: u8 = 1;
    const X106: u8 = 1;
    const X107: u8 = 1;
    const X108: u8 = 1;
    const X109: u8 = 1;
    const X110: u8 = 1;
    const X111: u8 = 1;
    const X112: u8 = 1;
    const X113: u8 = 1;
    const X114: u8 = 1;
    const X115: u8 = 1;
    const X116: u8 = 1;
    const X117: u8 = 1;
    const X118: u8 = 1;
    const X119: u8 = 1;
    const X120: u8 = 1;
    const X121: u8 = 1;
    const X122: u8 = 1;
    const X123: u8 = 1;
    const X124: u8 = 1;
    const X125: u8 = 1;
    const X126: u8 = 1;
    const X127: u8 = 1;
    const X128: u8 = 1;
    const X129: u8 = 1;
    const X130: u8 = 1;
    const X131: u8 = 1;
    const X132: u8 = 1;
    const X133: u8 = 1;
    const X134: u8 = 1;
    const X135: u8 = 1;
    const X136: u8 = 1;
    const X137: u8 = 1;
    const X138: u8 = 1;
    const X139: u8 = 1;
    const X140: u8 = 1;
    const X141: u8 = 1;
    const X142: u8 = 1;
    const X143: u8 = 1;
    const X144: u8 = 1;
    const X145: u8 = 1;
    const X146: u8 = 1;
    const X147: u8 = 1;
    const X148: u8 = 1;
    const X149: u8 = 1;
    const X150: u8 = 1;
    const X151: u8 = 1;
    const X152: u8 = 1;
    const X153: u8 = 1;
    const X154: u8 = 1;
    const X155: u8 = 1;
    const X156: u8 = 1;
    const X157: u8 = 1;
    const X158: u8 = 1;
    const X159: u8 = 1;
    const X160: u8 = 1;
    const X161: u8 = 1;
    const X162: u8 = 1;
    const X163: u8 = 1;
    const X164: u8 = 1;
    const X165: u8 = 1;
    const X166: u8 = 1;
    const X167: u8 = 1;
    const X168: u8 = 1;
    const X169: u8 = 1;
    const X170: u8 = 1;
    const X171: u8 = 1;
    const X172: u8 = 1;
    const X173: u8 = 1;
    const X174: u8 = 1;
    const X175: u8 = 1;
    const X176: u8 = 1;
    const X177: u8 = 1;
    const X178: u8 = 1;
    const X179: u8 = 1;
    const X180: u8 = 1;
    const X181: u8 = 1;
    const X182: u8 = 1;
    const X183: u8 = 1;
    const X184: u8 = 1;
    const X185: u8 = 1;
    const X186: u8 = 1;
    const X187: u8 = 1;
    const X188: u8 = 1;
    const X189: u8 = 1;
    const X190: u8 = 1;
    const X191: u8 = 1;
    const X192: u8 = 1;
    const X193: u8 = 1;
    const X194: u8 = 1;
    const X195: u8 = 1;
    const X196: u8 = 1;
    const X197: u8 = 1;
    const X198: u8 = 1;
    const X199: u8 = 1;
    const X200: u8 = 1;
    const X201: u8 = 1;
    const X202: u8 = 1;
    const X203: u8 = 1;
    const X204: u8 = 1;
    const X205: u8 = 1;
    const X206: u8 = 1;
    const X207: u8 = 1;
    const X208: u8 = 1;
    const X209: u8 = 1;
    const X210: u8 = 1;
    const X211: u8 = 1;
    const X212: u8 = 1;
    const X213: u8 = 1;
    const X214: u8 = 1;
    const X215: u8 = 1;
    const X216: u8 = 1;
    const X217: u8 = 1;
    const X218: u8 = 1;
    const X219: u8 = 1;
    const X220: u8 = 1;
    const X221: u8 = 1;
    const X222: u8 = 1;
    const X223: u8 = 1;
    const X224: u8 = 1;
    const X225: u8 = 1;
    const X226: u8 = 1;
    const X227: u8 = 1;
    const X228: u8 = 1;
    const X229: u8 = 1;
    const X230: u8 = 1;
    const X231: u8 = 1;
    const X232: u8 = 1;
    const X233: u8 = 1;
    const X234: u8 = 1;
    const X235: u8 = 1;
    const X236: u8 = 1;
    const X237: u8 = 1;
    const X238: u8 = 1;
    const X239: u8 = 1;
    const X240: u8 = 1;
    const X241: u8 = 1;
    const X242: u8 = 1;
    const X243: u8 = 1;
    const X244: u8 = 1;
    const X245: u8 = 1;
    const X246: u8 = 1;
    const X247: u8 = 1;
    const X248: u8 = 1;
    const X249: u8 = 1;
    const X250: u8 = 1;
    const X251: u8 = 1;
    const X252: u8 = 1;
    const X253: u8 = 1;
    const X254: u8 = 1;
    const X255: u8 = 1;
    const X256: u8 = 1;
    const X257: u8 = 1;
    const X258: u8 = 1;
    const X259: u8 = 1;
    const X260: u8 = 1;
    const X261: u8 = 1;
    const X262: u8 = 1;
    const X263: u8 = 1;
    const X264: u8 = 1;
    const X265: u8 = 1;
    const X266: u8 = 1;
    const X267: u8 = 1;
    const X268: u8 = 1;
    const X269: u8 = 1;
    const X270: u8 = 1;
    const X271: u8 = 1;
    const X272: u8 = 1;
    const X273: u8 = 1;
    const X274: u8 = 1;
    const X275: u8 = 1;
    const X276: u8 = 1;
    const X277: u8 = 1;
    const X278: u8 = 1;
    const X279: u8 = 1;
    const X280: u8 = 1;
    const X281: u8 = 1;
    const X282: u8 = 1;
    const X283: u8 = 1;
    const X284: u8 = 1;
    const X285: u8 = 1;
    const X286: u8 = 1;
    const X287: u8 = 1;
    const X288: u8 = 1;
    const X289: u8 = 1;
    const X290: u8 = 1;
    const X291: u8 = 1;
    const X292: u8 = 1;
    const X293: u8 = 1;
    const X294: u8 = 1;
    const X295: u8 = 1;
    const X296: u8 = 1;
    const X297: u8 = 1;
    const X298: u8 = 1;
    const X299: u8 = 1;
    const X300: u8 = 1;
    const X301: u8 = 1;
    const X302: u8 = 1;
    const X303: u8 = 1;
    const X304: u8 = 1;
    const X305: u8 = 1;
    const X306: u8 = 1;
    const X307: u8 = 1;
    const X308: u8 = 1;
    const X309: u8 = 1;
    const X310: u8 = 1;
    const X311: u8 = 1;
    const X312: u8 = 1;
    const X313: u8 = 1;
    const X314: u8 = 1;
    const X315: u8 = 1;
    const X316: u8 = 1;
    const X317: u8 = 1;
    const X318: u8 = 1;
    const X319: u8 = 1;
    const X320: u8 = 1;
    const X321: u8 = 1;
    const X322: u8 = 1;
    const X323: u8 = 1;
    const X324: u8 = 1;
    const X325: u8 = 1;
    const X326: u8 = 1;
    const X327: u8 = 1;
    const X328: u8 = 1;
    const X329: u8 = 1;
    const X330: u8 = 1;
    const X331: u8 = 1;
    const X332: u8 = 1;
    const X333: u8 = 1;
    const X334: u8 = 1;
    const X335: u8 = 1;
    const X336: u8 = 1;
    const X337: u8 = 1;
    const X338: u8 = 1;
    const X339: u8 = 1;
    const X340: u8 = 1;
    const X341: u8 = 1;
    const X342: u8 = 1;
    const X343: u8 = 1;
    const X344: u8 = 1;
    const X345: u8 = 1;
    const X346: u8 = 1;
    const X347: u8 = 1;
    const X348: u8 = 1;
    const X349: u8 = 1;
    const X350: u8 = 1;
    const X351: u8 = 1;
    const X352: u8 = 1;
    const X353: u8 = 1;
    const X354: u8 = 1;
    const X355: u8 = 1;
    const X356: u8 = 1;
    const X357: u8 = 1;
    const X358: u8 = 1;
    const X359: u8 = 1;
    const X360: u8 = 1;
    const X361: u8 = 1;
    const X362: u8 = 1;
    const X363: u8 = 1;
    const X364: u8 = 1;
    const X365: u8 = 1;
    const X366: u8 = 1;
    const X367: u8 = 1;
    const X368: u8 = 1;
    const X369: u8 = 1;
    const X370: u8 = 1;
    const X371: u8 = 1;
    const X372: u8 = 1;
    const X373: u8 = 1;
    const X374: u8 = 1;
    const X375: u8 = 1;
    const X376: u8 = 1;
    const X377: u8 = 1;
    const X378: u8 = 1;
    const X379: u8 = 1;
    const X380: u8 = 1;
    const X381: u8 = 1;
    const X382: u8 = 1;
    const X383: u8 = 1;
    const X384: u8 = 1;
    const X385: u8 = 1;
    const X386: u8 = 1;
    const X387: u8 = 1;
    const X388: u8 = 1;
    const X389: u8 = 1;
    const X390: u8 = 1;
    const X391: u8 = 1;
    const X392: u8 = 1;
    const X393: u8 = 1;
    const X394: u8 = 1;
    const X395: u8 = 1;
    const X396: u8 = 1;
    const X397: u8 = 1;
    const X398: u8 = 1;
    const X399: u8 = 1;
    const X400: u8 = 1;
    const X401: u8 = 1;
    const X402: u8 = 1;
    const X403: u8 = 1;
    const X404: u8 = 1;
    const X405: u8 = 1;
    const X406: u8 = 1;
    const X407: u8 = 1;
    const X408: u8 = 1;
    const X409: u8 = 1;
    const X410: u8 = 1;
    const X411: u8 = 1;
    const X412: u8 = 1;
    const X413: u8 = 1;
    const X414: u8 = 1;
    const X415: u8 = 1;
    const X416: u8 = 1;
    const X417: u8 = 1;
    const X418: u8 = 1;
    const X419: u8 = 1;
    const X420: u8 = 1;
    const X421: u8 = 1;
    const X422: u8 = 1;
    const X423: u8 = 1;
    const X424: u8 = 1;
    const X425: u8 = 1;
    const X426: u8 = 1;
    const X427: u8 = 1;
    const X428: u8 = 1;
    const X429: u8 = 1;
    const X430: u8 = 1;
    const X431: u8 = 1;
    const X432: u8 = 1;
    const X433: u8 = 1;
    const X434: u8 = 1;
    const X435: u8 = 1;
    const X436: u8 = 1;
    const X437: u8 = 1;
    const X438: u8 = 1;
    const X439: u8 = 1;
    const X440: u8 = 1;
    const X441: u8 = 1;
    const X442: u8 = 1;
    const X443: u8 = 1;
    const X444: u8 = 1;
    const X445: u8 = 1;
    const X446: u8 = 1;
    const X447: u8 = 1;
    const X448: u8 = 1;
    const X449: u8 = 1;
    const X450: u8 = 1;
    const X451: u8 = 1;
    const X452: u8 = 1;
    const X453: u8 = 1;
    const X454: u8 = 1;
    const X455: u8 = 1;
    const X456: u8 = 1;
    const X457: u8 = 1;
    const X458: u8 = 1;
    const X459: u8 = 1;
    const X460: u8 = 1;
    const X461: u8 = 1;
    const X462: u8 = 1;
    const X463: u8 = 1;
    const X464: u8 = 1;
    const X465: u8 = 1;
    const X466: u8 = 1;
    const X467: u8 = 1;
    const X468: u8 = 1;
    const X469: u8 = 1;
    const X470: u8 = 1;
    const X471: u8 = 1;
    const X472: u8 = 1;
    const X473: u8 = 1;
    const X474: u8 = 1;
    const X475: u8 = 1;
    const X476: u8 = 1;
    const X477: u8 = 1;
    const X478: u8 = 1;
    const X479: u8 = 1;
    const X480: u8 = 1;
    const X481: u8 = 1;
    const X482: u8 = 1;
    const X483: u8 = 1;
    const X484: u8 = 1;
    const X485: u8 = 1;
    const X486: u8 = 1;
    const X487: u8 = 1;
    const X488: u8 = 1;
    const X489: u8 = 1;
    const X490: u8 = 1;
    const X491: u8 = 1;
    const X492: u8 = 1;
    const X493: u8 = 1;
    const X494: u8 = 1;
    const X495: u8 = 1;
    const X496: u8 = 1;
    const X497: u8 = 1;
    const X498: u8 = 1;
    const X499: u8 = 1;
    /// a doc line
    ```

