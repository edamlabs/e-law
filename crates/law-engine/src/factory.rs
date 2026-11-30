/// What a constant of the module may call and still be model data. Two banks, both closed:
///
/// - the type factories of the standard library, by the dotted name an import resolves them to: a name made by one is
///   a declaration whatever its case (`Ref = TypedDict("Ref", {...})`), and moves with the companion that reads it;
/// - the builtins that build an immutable value. `dict`, `list` and `set` are left out on purpose: they would make a
///   mutable global, which the house bans anyway, so a constant that calls them stays where it is.
pub(crate) struct Factory;

impl Factory {
    const DECLARING: [&str; 17] = [
        "typing.TypedDict",
        "typing.NamedTuple",
        "typing.NewType",
        "typing.TypeVar",
        "typing.ParamSpec",
        "typing.TypeVarTuple",
        "typing_extensions.TypedDict",
        "typing_extensions.NamedTuple",
        "typing_extensions.NewType",
        "typing_extensions.TypeVar",
        "typing_extensions.ParamSpec",
        "typing_extensions.TypeVarTuple",
        "collections.namedtuple",
        "enum.Enum",
        "enum.IntEnum",
        "enum.StrEnum",
        "enum.Flag",
    ];
    const IMMUTABLE: [&str; 9] = [
        "frozenset",
        "tuple",
        "str",
        "int",
        "float",
        "bytes",
        "bool",
        "complex",
        "range",
    ];

    /// Whether a callee, written as the dotted name an import resolves it to, is a type factory.
    pub(crate) fn declares(origin: &str) -> bool {
        Self::DECLARING.contains(&origin)
    }

    /// Whether a builtin builds an immutable value.
    pub(crate) fn immutable(name: &str) -> bool {
        Self::IMMUTABLE.contains(&name)
    }
}
