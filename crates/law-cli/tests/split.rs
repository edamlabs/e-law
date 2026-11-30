//! Level 1 of stratification is a split: the entity goes to `<kind>.py`, its companions to `models.py`, every
//! importer is rewritten by the name it takes. A move alone fixes nothing, so it is never offered.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::{Out, Outcome, Project};

type Fault = Box<dyn std::error::Error>;

const MODULE: &str = "src/pkg/engines/cache.py";
const ENTITY: &str = "src/pkg/engines/cache/engine.py";
const MODELS: &str = "src/pkg/engines/cache/models.py";
const PROFILE: &str =
    "- kind: engine\n  home: [\"src/*/engines/**/*.py\"]\n  suffix: Engine\n  thresholds: {companions: 0, lines: 0}\n";
const RULE: &str = "- id: t.split
  message: over
  scope: {exclude: [\"**/__init__.py\", \"**/models.py\"]}
  severity: warning
  check: {engine: metric, kinds: [engine], measure: companions, over: companions, relocate: package}
  fix: {safety: unsafe}
  cases:
    invalid:
      - path: src/pkg/engines/cache.py
        code: \"class CacheKey: ...\\n\\n\\nclass CacheEngine: ...\\n\"
    fixed:
      - files: {src/pkg/engines/cache.py: \"class CacheKey: ...\\n\\n\\nclass CacheEngine: ...\\n\"}
        expect:
          src/pkg/engines/cache/engine.py: \"class CacheEngine: ...\\n\"
          src/pkg/engines/cache/models.py: \"class CacheKey: ...\\n\"
";
const LINES: &str = "- id: t.lines
  message: over
  scope: {exclude: [\"**/__init__.py\", \"**/models.py\"]}
  severity: warning
  check: {engine: metric, kinds: [engine], measure: lines, over: lines, relocate: package}
  fix: {safety: unsafe}
  cases:
    invalid:
      - path: src/pkg/engines/cache.py
        code: \"class CacheEngine: ...\\n\"
";
const BOTH: [&str; 2] = ["--fix", "--unsafe-fixes"];

const SOURCE: &str = "from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class CacheKey:
    name: str


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return key.name
";

fn world_of(rule: &str, source: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    let project = Project::with_rules("[\"src\", \"tests\"]", rule)?;
    project.file("cat/profiles/p.yml", PROFILE)?;
    project.file(MODULE, source)?;
    project.dir("tests")?;
    for (path, text) in files {
        project.file(path, text)?;
    }
    Ok(project)
}

fn world(source: &str, files: &[(&str, &str)]) -> Result<Project, Fault> {
    world_of(RULE, source, files)
}

fn text(project: &Project, relative: &str) -> Result<String, Fault> {
    Ok(fs::read_to_string(project.path().join(relative))?)
}

fn split(source: &str, entity: &str, models: &str) -> Outcome {
    let project = world(source, &[])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, ENTITY)?, entity);
    assert_eq!(text(&project, MODELS)?, models);
    assert!(!project.path().join(MODULE).exists());
    Ok(())
}

fn rewrites(before: &str, after: &str) -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    let project = world(source, &[("src/pkg/app.py", before)])?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(text(&project, "src/pkg/app.py")?, after, "{out:?}");
    Ok(())
}

fn blocked(out: &Out, why: &str) {
    assert_eq!(out.code, 2, "{out:?}");
    assert!(out.stderr.contains(why), "{}", out.stderr);
}

fn untouched(project: &Project, source: &str, files: &[(&str, &str)]) -> Outcome {
    assert_eq!(text(project, MODULE)?, source);
    assert!(!project.path().join(ENTITY).exists());
    assert!(!project.path().join(MODELS).exists());
    for (path, expected) in files {
        assert_eq!(text(project, path)?, *expected, "{path}");
    }
    Ok(())
}

fn refused(source: &str, files: &[(&str, &str)], why: &str) -> Outcome {
    let project = world(source, files)?;
    let out = project.check(&BOTH)?;
    blocked(&out, why);
    untouched(&project, source, files)
}

///// the module: where each piece goes /////

#[test]
fn split_the_entity_stays_the_companions_go_with_the_imports_they_use() -> Outcome {
    split(
        SOURCE,
        "from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return key.name
",
        "from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class CacheKey:
    name: str
",
    )
}

#[test]
fn split_an_aliased_import_goes_by_the_part_a_companion_uses() -> Outcome {
    split(
        "from collections.abc import Mapping as Map, Sequence


class CacheKey:
    parts: Map[str, str]


class CacheEngine:
    def all(self) -> Sequence[str]: ...
",
        "from collections.abc import Sequence


class CacheEngine:
    def all(self) -> Sequence[str]: ...
",
        "from collections.abc import Mapping as Map


class CacheKey:
    parts: Map[str, str]
",
    )
}

#[test]
fn split_the_import_sections_of_the_module_keep_their_blank_line_in_models() -> Outcome {
    split(
        "from enum import StrEnum
from typing import Final

import msgspec

from pkg.infra import Opened


class Route(StrEnum):
    SEARCH = \"/search\"


class Wire(msgspec.Struct):
    q: str


class CacheEngine:
    ready: Final = Opened
",
        "from typing import Final

from pkg.infra import Opened


class CacheEngine:
    ready: Final = Opened
",
        "from enum import StrEnum

import msgspec


class Route(StrEnum):
    SEARCH = \"/search\"


class Wire(msgspec.Struct):
    q: str
",
    )
}

#[test]
fn split_an_import_both_use_stays_and_goes_and_the_models_import_follows_the_last_one() -> Outcome {
    split(
        "import os
from dataclasses import dataclass


@dataclass
class CacheKey:
    root: str = os.sep


class CacheEngine:
    def path(self, key: CacheKey) -> str:
        return os.path.join(key.root, \"x\")
",
        "import os

from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def path(self, key: CacheKey) -> str:
        return os.path.join(key.root, \"x\")
",
        "import os
from dataclasses import dataclass


@dataclass
class CacheKey:
    root: str = os.sep
",
    )
}

#[test]
fn split_the_entity_imports_only_the_companions_it_uses_and_the_others_still_go() -> Outcome {
    split(
        "class CacheKey: ...


class CacheHit: ...


class CacheEngine:
    def get(self, key: CacheKey) -> None: ...
",
        "from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def get(self, key: CacheKey) -> None: ...
",
        "class CacheKey: ...


class CacheHit: ...
",
    )
}

#[test]
fn split_an_entity_that_uses_no_companion_imports_no_models() -> Outcome {
    split(
        "class CacheKey: ...


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "class CacheKey: ...
",
    )
}

#[test]
fn split_companions_keep_their_order_decorators_and_the_comments_above_them() -> Outcome {
    split(
        "# the engine

from functools import cache


# the key
@cache
class CacheKey: ...


class CacheEngine: ...


class CacheHit: ...
",
        "# the engine


class CacheEngine: ...
",
        "from functools import cache


# the key
@cache
class CacheKey: ...


class CacheHit: ...
",
    )
}

#[test]
fn split_the_docstring_and_the_constants_stay_and_the_future_import_goes_with_both() -> Outcome {
    split(
        "\"\"\"The cache.\"\"\"

from __future__ import annotations

LIMIT = 3


class CacheKey:
    name: str


class CacheEngine:
    limit = LIMIT

    def get(self, key: CacheKey) -> str: ...
",
        "\"\"\"The cache.\"\"\"

from __future__ import annotations

from pkg.engines.cache.models import CacheKey

LIMIT = 3


class CacheEngine:
    limit = LIMIT

    def get(self, key: CacheKey) -> str: ...
",
        "from __future__ import annotations


class CacheKey:
    name: str
",
    )
}

#[test]
fn split_a_docstring_alone_gets_the_models_import_after_it() -> Outcome {
    split(
        "\"\"\"The cache.\"\"\"


class CacheKey: ...


class CacheEngine:
    def get(self, key: CacheKey) -> None: ...
",
        "\"\"\"The cache.\"\"\"

from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def get(self, key: CacheKey) -> None: ...
",
        "class CacheKey: ...
",
    )
}

#[test]
fn split_a_function_and_a_constant_of_the_module_stay_with_the_entity() -> Outcome {
    split(
        "LIMIT: int = 3


class CacheKey: ...


def build() -> int:
    return LIMIT


class CacheEngine: ...
",
        "LIMIT: int = 3


def build() -> int:
    return LIMIT


class CacheEngine: ...
",
        "class CacheKey: ...
",
    )
}

#[test]
fn split_a_string_annotation_counts_as_a_use() -> Outcome {
    split(
        "from typing import Sequence


class CacheKey:
    rows: \"Sequence[str]\"


class CacheEngine:
    def get(self, key: \"CacheKey\") -> None: ...
",
        "from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def get(self, key: \"CacheKey\") -> None: ...
",
        "from typing import Sequence


class CacheKey:
    rows: \"Sequence[str]\"
",
    )
}

///// the importers: by the name each takes /////

#[test]
fn split_from_imports_go_where_the_names_went() -> Outcome {
    rewrites(
        "from pkg.engines.cache import CacheEngine
from pkg.engines.cache import CacheKey
from pkg.engines.cache import CacheEngine, CacheKey
from pkg.engines.cache import CacheKey as Key, CacheEngine as Engine
",
        "from pkg.engines.cache.engine import CacheEngine
from pkg.engines.cache.models import CacheKey
from pkg.engines.cache.engine import CacheEngine
from pkg.engines.cache.models import CacheKey
from pkg.engines.cache.engine import CacheEngine as Engine
from pkg.engines.cache.models import CacheKey as Key
",
    )
}

#[test]
fn split_a_from_import_of_one_home_keeps_its_layout_and_a_mixed_one_is_written_out() -> Outcome {
    rewrites(
        "from pkg.engines.cache import (
    CacheKey,
    CacheKey as Key,
)
from pkg.engines.cache import (
    CacheEngine,
    CacheKey,
)
",
        "from pkg.engines.cache.models import (
    CacheKey,
    CacheKey as Key,
)
from pkg.engines.cache.engine import CacheEngine
from pkg.engines.cache.models import CacheKey
",
    )
}

#[test]
fn split_a_mixed_from_import_keeps_its_indentation() -> Outcome {
    rewrites(
        "if x:
    from pkg.engines.cache import CacheEngine, CacheKey
",
        "if x:
    from pkg.engines.cache.engine import CacheEngine
    from pkg.engines.cache.models import CacheKey
",
    )
}

#[test]
fn split_a_plain_import_becomes_the_imports_its_chains_need() -> Outcome {
    rewrites(
        "import pkg.engines.cache

x = pkg.engines.cache.CacheEngine()
k = pkg.engines.cache.CacheKey(\"a\")
",
        "import pkg.engines.cache.engine
import pkg.engines.cache.models

x = pkg.engines.cache.engine.CacheEngine()
k = pkg.engines.cache.models.CacheKey(\"a\")
",
    )
}

#[test]
fn split_a_plain_import_of_one_home_needs_one_import() -> Outcome {
    rewrites(
        "import os, pkg.engines.cache, sys

k = pkg.engines.cache.CacheKey(\"a\")
",
        "import os, pkg.engines.cache.models, sys

k = pkg.engines.cache.models.CacheKey(\"a\")
",
    )
}

#[test]
fn split_a_plain_import_among_others_with_two_homes_is_joined_by_commas() -> Outcome {
    rewrites(
        "import os, pkg.engines.cache

x = pkg.engines.cache.CacheEngine()
k = pkg.engines.cache.CacheKey(\"a\")
",
        "import os, pkg.engines.cache.engine, pkg.engines.cache.models

x = pkg.engines.cache.engine.CacheEngine()
k = pkg.engines.cache.models.CacheKey(\"a\")
",
    )
}

#[test]
fn split_an_aliased_import_keeps_its_alias_when_one_home_is_used() -> Outcome {
    rewrites(
        "import pkg.engines.cache as c

k = c.CacheKey(\"a\")
",
        "import pkg.engines.cache.models as c

k = c.CacheKey(\"a\")
",
    )
}

#[test]
fn split_an_aliased_import_of_two_homes_binds_one_alias_each() -> Outcome {
    rewrites(
        "import pkg.engines.cache as c

x = c.CacheEngine()
k = c.CacheKey(\"a\")
",
        "import pkg.engines.cache.engine as c_engine
import pkg.engines.cache.models as c_models

x = c_engine.CacheEngine()
k = c_models.CacheKey(\"a\")
",
    )
}

#[test]
fn split_the_module_as_a_name_binds_the_home_it_uses() -> Outcome {
    rewrites(
        "from pkg.engines import cache

k = cache.CacheKey(\"a\")
",
        "from pkg.engines.cache import models as cache

k = cache.CacheKey(\"a\")
",
    )
}

#[test]
fn split_the_module_as_a_name_with_two_homes_binds_one_name_each() -> Outcome {
    rewrites(
        "from pkg.engines import cache as k, Thing

x = k.CacheEngine()
y = k.CacheKey(\"a\")
",
        "from pkg.engines import Thing
from pkg.engines.cache import engine as k_engine
from pkg.engines.cache import models as k_models

x = k_engine.CacheEngine()
y = k_models.CacheKey(\"a\")
",
    )
}

#[test]
fn split_a_module_never_used_by_name_keeps_the_entity() -> Outcome {
    rewrites(
        "from pkg.engines import cache
import pkg.engines.cache as c
",
        "from pkg.engines.cache import engine as cache
import pkg.engines.cache.engine as c
",
    )
}

#[test]
fn split_type_checking_imports_and_string_annotations_are_routed_too() -> Outcome {
    rewrites(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import pkg.engines.cache


def f(k: \"pkg.engines.cache.CacheKey\") -> \"pkg.engines.cache.CacheEngine\": ...
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import pkg.engines.cache.engine
    import pkg.engines.cache.models


def f(k: \"pkg.engines.cache.models.CacheKey\") -> \"pkg.engines.cache.engine.CacheEngine\": ...
",
    )
}

#[test]
fn split_tests_are_importers_and_their_strings_go_by_the_name() -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    let project = world(
        source,
        &[(
            "tests/test_cache.py",
            "import pkg.engines.cache
from pkg.engines.cache import CacheEngine, CacheKey


def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.CacheEngine.get\")
    mocker.patch('pkg.engines.cache.CacheKey')
    assert pkg.engines.cache.CacheKey and CacheEngine and CacheKey
",
        )],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "import pkg.engines.cache.models
from pkg.engines.cache.engine import CacheEngine
from pkg.engines.cache.models import CacheKey


def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.engine.CacheEngine.get\")
    mocker.patch('pkg.engines.cache.models.CacheKey')
    assert pkg.engines.cache.models.CacheKey and CacheEngine and CacheKey
"
    );
    Ok(())
}

#[test]
fn split_a_file_that_only_patches_the_module_by_string_is_rewritten() -> Outcome {
    rewrites(
        "def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.CacheKey\")
    mocker.patch(\"pkg.engines.cache.CacheEngine.get\")
    mocker.patch(\"pkg.engines.cachex.CacheKey\")
    log(\"pkg.engines.cache.CacheKey is gone\")
",
        "def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.models.CacheKey\")
    mocker.patch(\"pkg.engines.cache.engine.CacheEngine.get\")
    mocker.patch(\"pkg.engines.cachex.CacheKey\")
    log(\"pkg.engines.cache.CacheKey is gone\")
",
    )
}

///// constants a companion reads: model data /////

#[test]
fn split_a_constant_a_companion_reads_goes_to_models_with_it() -> Outcome {
    split(
        "LIMIT = 3


class CacheKey:
    limit = LIMIT


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "LIMIT = 3


class CacheKey:
    limit = LIMIT
",
    )
}

#[test]
fn split_a_constant_both_read_goes_to_models_and_the_entity_imports_it() -> Outcome {
    split(
        "LIMIT = 3


class CacheKey:
    limit = LIMIT


class CacheEngine:
    limit = LIMIT
",
        "from pkg.engines.cache.models import LIMIT


class CacheEngine:
    limit = LIMIT
",
        "LIMIT = 3


class CacheKey:
    limit = LIMIT
",
    )
}

#[test]
fn split_the_constants_a_moved_constant_reads_go_too_and_the_others_stay() -> Outcome {
    split(
        "from typing import Final

BASE: Final = 3
LIMIT: Final[int] = BASE * 2
NAMES = (\"a\", \"b\")


class CacheKey:
    limit = LIMIT


class CacheEngine:
    names = NAMES
",
        "NAMES = (\"a\", \"b\")


class CacheEngine:
    names = NAMES
",
        "from typing import Final

BASE: Final = 3
LIMIT: Final[int] = BASE * 2


class CacheKey:
    limit = LIMIT
",
    )
}

#[test]
fn split_a_constant_that_reads_a_companion_goes_with_it_and_the_importers_follow() -> Outcome {
    let source = "class CacheKey: ...


DEFAULT = CacheKey
LIMIT = 3


class CacheHit:
    limit = LIMIT
    key = DEFAULT


class CacheEngine: ...
";
    let project = world(
        source,
        &[(
            "tests/test_cache.py",
            "from pkg.engines.cache import LIMIT, CacheEngine


def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.LIMIT\")
    assert LIMIT and CacheEngine
",
        )],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "from pkg.engines.cache.engine import CacheEngine
from pkg.engines.cache.models import LIMIT


def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.models.LIMIT\")
    assert LIMIT and CacheEngine
"
    );
    assert_eq!(
        text(&project, MODELS)?,
        "class CacheKey: ...


DEFAULT = CacheKey
LIMIT = 3


class CacheHit:
    limit = LIMIT
    key = DEFAULT
"
    );
    Ok(())
}

#[test]
fn split_a_constant_that_calls_reads_what_stays_or_is_private_is_still_refused() -> Outcome {
    refused(
        "SIZE = build()


class CacheKey:
    size = SIZE


class CacheEngine: ...
",
        &[],
        "a companion reads `SIZE`",
    )?;
    refused(
        "def build() -> int: ...


LIMIT = build


class CacheKey:
    limit = LIMIT


class CacheEngine: ...
",
        &[],
        "a companion reads `build`",
    )?;
    refused(
        "_LIMIT = 3


class CacheKey:
    limit = _LIMIT


class CacheEngine: ...
",
        &[],
        "a companion reads `_LIMIT`",
    )
}

#[test]
fn split_a_constant_built_by_a_call_to_imports_goes_with_its_companions() -> Outcome {
    split(
        "from datetime import timedelta
from typing import Final

MARGIN: Final[timedelta] = timedelta(minutes=5)


class CacheKey:
    margin = MARGIN


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "from datetime import timedelta
from typing import Final

MARGIN: Final[timedelta] = timedelta(minutes=5)


class CacheKey:
    margin = MARGIN
",
    )
}

#[test]
fn split_a_call_that_reads_a_constant_that_calls_moves_with_it_and_the_entity_imports_what_it_reads() -> Outcome {
    split(
        "from datetime import timedelta

BASE = timedelta(minutes=5)
LIMIT = timedelta(seconds=BASE.seconds)


class CacheKey:
    limit = LIMIT


class CacheEngine:
    limit = LIMIT
",
        "from pkg.engines.cache.models import LIMIT


class CacheEngine:
    limit = LIMIT
",
        "from datetime import timedelta

BASE = timedelta(minutes=5)
LIMIT = timedelta(seconds=BASE.seconds)


class CacheKey:
    limit = LIMIT
",
    )
}

#[test]
fn split_a_call_may_pass_builtins_to_what_it_calls() -> Outcome {
    split(
        "from typing import Final, TypedDict

Ref: Final = TypedDict(\"Ref\", {\"id\": str})


class CacheKey:
    ref: Ref


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "from typing import Final, TypedDict

Ref: Final = TypedDict(\"Ref\", {\"id\": str})


class CacheKey:
    ref: Ref
",
    )
}

#[test]
fn split_a_call_that_reads_what_stays_or_is_no_import_is_still_refused() -> Outcome {
    refused(
        "from datetime import timedelta

base = 3
LIMIT = timedelta(seconds=base)


class CacheKey:
    limit = LIMIT


class CacheEngine: ...
",
        &[],
        "a companion reads `LIMIT`",
    )?;
    refused(
        "def build() -> int: ...


LIMIT = build()


class CacheKey:
    limit = LIMIT


class CacheEngine: ...
",
        &[],
        "a companion reads `LIMIT`",
    )?;
    refused(
        "from datetime import timedelta

LIMIT = timedelta(seconds=(lambda: 3)())


class CacheKey:
    limit = LIMIT


class CacheEngine: ...
",
        &[],
        "a companion reads `LIMIT`",
    )
}

///// type factories: a declaration is model data whatever its case /////

fn declared(import: &str, declaration: &str) -> Outcome {
    split(
        &format!("{import}\n\n{declaration}\n\n\nclass CacheKey:\n    ref = Ref\n\n\nclass CacheEngine: ...\n"),
        "class CacheEngine: ...\n",
        &format!("{import}\n\n{declaration}\n\n\nclass CacheKey:\n    ref = Ref\n"),
    )
}

#[test]
fn split_a_declaration_built_by_a_type_factory_goes_with_the_companion_that_reads_it() -> Outcome {
    [
        (
            "from typing import TypedDict",
            "Ref = TypedDict(\"Ref\", {\"$ref\": str})",
        ),
        (
            "from typing import NamedTuple",
            "Ref = NamedTuple(\"Ref\", [(\"id\", str)])",
        ),
        ("from typing import NewType", "Ref = NewType(\"Ref\", str)"),
        ("from typing import TypeVar", "Ref = TypeVar(\"Ref\")"),
        ("from typing import ParamSpec", "Ref = ParamSpec(\"Ref\")"),
        ("from typing import TypeVarTuple", "Ref = TypeVarTuple(\"Ref\")"),
        (
            "from typing_extensions import TypedDict",
            "Ref = TypedDict(\"Ref\", {\"id\": str})",
        ),
        (
            "from typing_extensions import NamedTuple",
            "Ref = NamedTuple(\"Ref\", [(\"id\", str)])",
        ),
        ("from typing_extensions import NewType", "Ref = NewType(\"Ref\", str)"),
        ("from typing_extensions import TypeVar", "Ref = TypeVar(\"Ref\")"),
        ("from typing_extensions import ParamSpec", "Ref = ParamSpec(\"Ref\")"),
        (
            "from typing_extensions import TypeVarTuple",
            "Ref = TypeVarTuple(\"Ref\")",
        ),
        (
            "from collections import namedtuple",
            "Ref = namedtuple(\"Ref\", \"id\")",
        ),
        ("from enum import Enum", "Ref = Enum(\"Ref\", \"A B\")"),
        ("from enum import IntEnum", "Ref = IntEnum(\"Ref\", \"A B\")"),
        ("from enum import StrEnum", "Ref = StrEnum(\"Ref\", \"A B\")"),
        ("from enum import Flag", "Ref = Flag(\"Ref\", \"A B\")"),
    ]
    .into_iter()
    .try_for_each(|(import, declaration)| declared(import, declaration))
}

#[test]
fn split_a_factory_is_resolved_through_the_imports_of_the_module() -> Outcome {
    declared(
        "from typing import TypedDict as Shape",
        "Ref = Shape(\"Ref\", {\"id\": str})",
    )?;
    declared("import typing as t", "Ref = t.TypedDict(\"Ref\", {\"id\": str})")?;
    declared("import typing", "Ref = typing.NewType(\"Ref\", str)")?;
    declared("import collections", "Ref = collections.namedtuple(\"Ref\", \"id\")")
}

#[test]
fn split_a_type_variable_both_read_goes_to_models_and_the_entity_imports_it() -> Outcome {
    split(
        "from typing import TypeVar

Key = TypeVar(\"Key\")


class CacheKey:
    key: Key


class CacheEngine:
    key: Key
",
        "from pkg.engines.cache.models import Key


class CacheEngine:
    key: Key
",
        "from typing import TypeVar

Key = TypeVar(\"Key\")


class CacheKey:
    key: Key
",
    )
}

#[test]
fn split_a_declaration_only_the_entity_reads_stays_with_it() -> Outcome {
    split(
        "from typing import TypeVar

Key = TypeVar(\"Key\")


class CacheKey: ...


class CacheEngine:
    key: Key
",
        "from typing import TypeVar

Key = TypeVar(\"Key\")


class CacheEngine:
    key: Key
",
        "class CacheKey: ...\n",
    )
}

#[test]
fn split_a_call_to_an_immutable_builtin_builds_a_constant_that_moves() -> Outcome {
    split(
        "KEYS = frozenset({\"a\", \"b\"})
PAIR = tuple((1, 2))


class CacheKey:
    keys = KEYS
    pair = PAIR


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "KEYS = frozenset({\"a\", \"b\"})
PAIR = tuple((1, 2))


class CacheKey:
    keys = KEYS
    pair = PAIR
",
    )
}

#[test]
fn split_a_call_to_a_mutable_builtin_or_a_shadowed_one_is_still_refused() -> Outcome {
    for call in ["list((1, 2))", "dict(a=1)", "set((1, 2))", "print(1)"] {
        refused(
            &format!("KEYS = {call}\n\n\nclass CacheKey:\n    keys = KEYS\n\n\nclass CacheEngine: ...\n"),
            &[],
            "a companion reads `KEYS`",
        )?;
    }
    refused(
        "def tuple(items: object) -> int: ...


KEYS = tuple((1, 2))


class CacheKey:
    keys = KEYS


class CacheEngine: ...
",
        &[],
        "a companion reads `KEYS`",
    )
}

#[test]
fn split_a_declaration_built_by_anything_but_a_type_factory_is_still_refused() -> Outcome {
    for (import, declaration) in [
        ("from pkg.util import make", "Ref = make(\"Ref\")"),
        ("from other import TypedDict", "Ref = TypedDict(\"Ref\", {\"id\": str})"),
        (
            "import other as typing",
            "Ref = typing.TypedDict(\"Ref\", {\"id\": str})",
        ),
        ("from typing import Any", "Ref = Any(\"Ref\")"),
    ] {
        refused(
            &format!("{import}\n\n{declaration}\n\n\nclass CacheKey:\n    ref = Ref\n\n\nclass CacheEngine: ...\n"),
            &[],
            "a companion reads `Ref`",
        )?;
    }
    refused(
        "def TypedDict(name: str) -> int: ...


Ref = TypedDict(\"Ref\")


class CacheKey:
    ref = Ref


class CacheEngine: ...
",
        &[],
        "a companion reads `Ref`",
    )?;
    refused(
        "from typing import TypedDict

Ref = TypedDict


class CacheKey:
    ref = Ref


class CacheEngine: ...
",
        &[],
        "a companion reads `Ref`",
    )
}

///// PEP 695 aliases: declarations /////

#[test]
fn split_a_type_alias_a_companion_reads_goes_to_models_with_it() -> Outcome {
    split(
        "type Name = str


class CacheKey:
    name: Name


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "type Name = str


class CacheKey:
    name: Name
",
    )
}

#[test]
fn split_a_type_alias_both_read_goes_to_models_and_the_entity_imports_it() -> Outcome {
    split(
        "type Name[T] = dict[str, T]


class CacheKey:
    name: Name[int]


class CacheEngine:
    name: Name[str]
",
        "from pkg.engines.cache.models import Name


class CacheEngine:
    name: Name[str]
",
        "type Name[T] = dict[str, T]


class CacheKey:
    name: Name[int]
",
    )
}

#[test]
fn split_a_type_alias_only_the_entity_reads_stays_and_imports_the_companion_it_names() -> Outcome {
    split(
        "type Keys = list[CacheKey]


class CacheKey: ...


class CacheEngine:
    keys: Keys
",
        "from pkg.engines.cache.models import CacheKey


type Keys = list[CacheKey]


class CacheEngine:
    keys: Keys
",
        "class CacheKey: ...
",
    )
}

#[test]
fn split_a_type_alias_a_companion_reads_that_reads_what_stays_is_refused() -> Outcome {
    refused(
        "type Alias = CacheEngine


class CacheKey:
    alias: Alias


class CacheEngine: ...
",
        &[],
        "a companion reads `CacheEngine`",
    )
}

///// TYPE_CHECKING blocks: imports, each file with what its code uses /////

#[test]
fn split_a_type_checking_block_is_shared_by_what_each_file_uses() -> Outcome {
    split(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened
    from pkg.other import Closed


class CacheKey:
    opened: \"Opened\"


class CacheEngine:
    closed: \"Closed\"
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.other import Closed


class CacheEngine:
    closed: \"Closed\"
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened


class CacheKey:
    opened: \"Opened\"
",
    )
}

#[test]
fn split_a_type_checking_block_only_the_companions_use_goes_with_its_import() -> Outcome {
    split(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened


class CacheKey:
    opened: \"Opened\"


class CacheEngine: ...
",
        "class CacheEngine: ...
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened


class CacheKey:
    opened: \"Opened\"
",
    )
}

#[test]
fn split_a_type_checking_block_only_the_entity_uses_stays_and_models_has_none() -> Outcome {
    split(
        "import typing

if typing.TYPE_CHECKING:
    from pkg.infra import Opened


class CacheKey: ...


class CacheEngine:
    opened: \"Opened\"
",
        "import typing

if typing.TYPE_CHECKING:
    from pkg.infra import Opened


class CacheEngine:
    opened: \"Opened\"
",
        "class CacheKey: ...
",
    )
}

#[test]
fn split_a_type_checking_block_with_more_than_one_import_is_cut_by_item() -> Outcome {
    split(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened, Closed


class CacheKey:
    opened: \"Opened\"


class CacheEngine:
    closed: \"Closed\"
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Closed


class CacheEngine:
    closed: \"Closed\"
",
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pkg.infra import Opened


class CacheKey:
    opened: \"Opened\"
",
    )
}

///// a name the module only imports: where the import ends up /////

const TIMES: &str = "import time


class CacheKey:
    stamp = time.time


class CacheEngine:
    def now(self) -> float:
        return time.time()
";

#[test]
fn split_a_name_the_module_imports_is_routed_to_the_file_that_keeps_the_import() -> Outcome {
    let project = world(
        TIMES,
        &[
            (
                "src/pkg/app.py",
                "from pkg.engines import cache
from pkg.engines.cache import time as clock

x = cache.time
",
            ),
            (
                "tests/test_cache.py",
                "def test_it(mocker, monkeypatch) -> None:
    mocker.patch(\"pkg.engines.cache.time\")
",
            ),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "from pkg.engines.cache import engine as cache
from pkg.engines.cache.engine import time as clock

x = cache.time
"
    );
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "def test_it(mocker, monkeypatch) -> None:
    mocker.patch(\"pkg.engines.cache.engine.time\")
"
    );
    Ok(())
}

#[test]
fn split_a_name_only_the_companions_import_is_routed_to_models() -> Outcome {
    let source = "import time


class CacheKey:
    stamp = time.time


class CacheEngine: ...
";
    let project = world(
        source,
        &[
            (
                "src/pkg/app.py",
                "import pkg.engines.cache

x = pkg.engines.cache.time
",
            ),
            (
                "tests/test_cache.py",
                "def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.time\")
",
            ),
        ],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "import pkg.engines.cache.models

x = pkg.engines.cache.models.time
"
    );
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "def test_it(mocker) -> None:
    mocker.patch(\"pkg.engines.cache.models.time\")
"
    );
    Ok(())
}

#[test]
fn split_a_module_patched_by_attribute_name_is_routed_by_that_name() -> Outcome {
    let source = "import time


class CacheKey:
    stamp = time.time


class CacheEngine: ...
";
    let project = world(
        source,
        &[(
            "tests/test_cache.py",
            "from pkg.engines import cache


def test_it(monkeypatch) -> None:
    monkeypatch.setattr(cache, \"time\", None)
    monkeypatch.setattr(cache, \"label\", None)
",
        )],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "from pkg.engines.cache import models as cache


def test_it(monkeypatch) -> None:
    monkeypatch.setattr(cache, \"time\", None)
    monkeypatch.setattr(cache, \"label\", None)
"
    );
    Ok(())
}

#[test]
fn split_a_module_patched_by_attribute_name_of_a_plain_import_is_respelled() -> Outcome {
    let source = "import time


class CacheKey:
    stamp = time.time


class CacheEngine: ...
";
    let project = world(
        source,
        &[(
            "tests/test_cache.py",
            "import pkg.engines.cache


def test_it(monkeypatch) -> None:
    monkeypatch.setattr(pkg.engines.cache, \"time\", None)
",
        )],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "tests/test_cache.py")?,
        "import pkg.engines.cache.models


def test_it(monkeypatch) -> None:
    monkeypatch.setattr(pkg.engines.cache.models, \"time\", None)
"
    );
    Ok(())
}

#[test]
fn split_the_imports_written_for_two_homes_are_in_the_order_of_their_modules() -> Outcome {
    let sorted = |text: &str| {
        text.replace("engines", "processors")
            .replace("kinds: [engine]", "kinds: [processor]")
            .replace("kind: engine", "kind: processor")
            .replace("Engine", "Processor")
    };
    let project = Project::with_rules("[\"src\", \"tests\"]", &sorted(RULE))?;
    project.file("cat/profiles/p.yml", &sorted(PROFILE))?;
    project.dir("tests")?;
    project.file(
        "src/pkg/processors/cache.py",
        "class CacheKey: ...\n\n\nclass CacheProcessor: ...\n",
    )?;
    project.file(
        "src/pkg/app.py",
        "import pkg.processors.cache
from pkg.processors.cache import CacheKey, CacheProcessor

x = pkg.processors.cache.CacheKey
y = pkg.processors.cache.CacheProcessor
",
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/app.py")?,
        "import pkg.processors.cache.models
import pkg.processors.cache.processor
from pkg.processors.cache.models import CacheKey
from pkg.processors.cache.processor import CacheProcessor

x = pkg.processors.cache.models.CacheKey
y = pkg.processors.cache.processor.CacheProcessor
"
    );
    Ok(())
}

#[test]
fn split_a_models_import_past_the_line_is_wrapped_one_name_to_a_line() -> Outcome {
    let names: Vec<String> = (0..8).map(|at| format!("CacheKeyNumber{at}")).collect();
    let classes: String = names
        .iter()
        .map(|name| ["class ", name, ": ...\n\n\n"].concat())
        .collect();
    let uses: String = names.iter().map(|name| ["    ", name, ",\n"].concat()).collect();
    let wrapped: String = names.iter().map(|name| ["    ", name, ",\n"].concat()).collect();
    split(
        &format!("{classes}class CacheEngine:\n    keys = (\n{uses}    )\n"),
        &format!(
            "from pkg.engines.cache.models import (\n{wrapped})\n\n\nclass CacheEngine:\n    keys = (\n{uses}    )\n"
        ),
        &format!("{}\n", classes.trim_end()),
    )
}

///// the inserted import is sorted: first-party last /////

#[test]
fn split_the_models_import_goes_among_the_first_party_imports_in_order() -> Outcome {
    split(
        "from __future__ import annotations

import os

from pkg.a import A
from pkg.z import Z


class CacheKey: ...


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return os.sep + str(A) + str(Z)
",
        "from __future__ import annotations

import os

from pkg.a import A
from pkg.engines.cache.models import CacheKey
from pkg.z import Z


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return os.sep + str(A) + str(Z)
",
        "from __future__ import annotations


class CacheKey: ...
",
    )
}

#[test]
fn split_the_models_import_opens_a_section_after_the_others_when_none_is_first_party() -> Outcome {
    split(
        "from __future__ import annotations

import os


class CacheKey: ...


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return os.sep
",
        "from __future__ import annotations

import os

from pkg.engines.cache.models import CacheKey


class CacheEngine:
    def get(self, key: CacheKey) -> str:
        return os.sep
",
        "from __future__ import annotations


class CacheKey: ...
",
    )
}

///// refusals: the finding stays, nothing is written /////

#[test]
fn split_a_companion_that_reads_a_function_a_private_or_the_entity_is_refused() -> Outcome {
    refused(
        "def build() -> int: ...


class CacheKey:
    size = build()


class CacheEngine: ...
",
        &[],
        "a companion reads `build`",
    )?;
    refused(
        "_NONE = object()


class CacheKey:
    none = _NONE


class CacheEngine: ...
",
        &[],
        "a companion reads `_NONE`",
    )?;
    refused(
        "class CacheKey:
    engine: \"CacheEngine\"


class CacheEngine: ...
",
        &[],
        "a companion reads `CacheEngine`",
    )
}

#[test]
fn split_a_top_level_statement_with_effects_is_refused() -> Outcome {
    refused(
        "class CacheKey: ...


class CacheEngine: ...


register(CacheEngine)
",
        &[],
        "7: a top-level statement",
    )?;
    refused(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from x import Y
else:
    Y = None


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "3: a top-level statement",
    )?;
    refused(
        "from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from x import Y

    Z = Y


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "3: a top-level statement",
    )?;
    refused(
        "if DEBUG:
    from x import Y


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "1: a top-level statement",
    )?;
    refused(
        "__all__ = [\"CacheEngine\"]


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "1: a top-level statement",
    )
}

///// lazy-export tables: a name and the module that holds it /////

const TABLE: &str = "from collections.abc import Mapping
from importlib import import_module
from types import MappingProxyType
from typing import Final

PUBLIC: Final[Mapping[str, str]] = MappingProxyType(
    {
        \"CacheKey\": \"pkg.engines.cache\",
        \"CacheEngine\": \"pkg.engines.cache\",
        \"Other\": \"pkg.other\",
    }
)


def load(name: str) -> object:
    return getattr(import_module(PUBLIC[name]), name)
";

#[test]
fn split_a_lazy_table_entry_names_the_home_of_its_key() -> Outcome {
    let project = world(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[("src/pkg/__init__.py", TABLE)],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(
        text(&project, "src/pkg/__init__.py")?,
        TABLE
            .replace(
                "\"CacheKey\": \"pkg.engines.cache\"",
                "\"CacheKey\": \"pkg.engines.cache.models\""
            )
            .replace(
                "\"CacheEngine\": \"pkg.engines.cache\"",
                "\"CacheEngine\": \"pkg.engines.cache.engine\""
            )
    );
    Ok(())
}

#[test]
fn split_a_module_named_whole_by_anything_but_a_lazy_table_entry_of_its_own_name_is_refused() -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    refused(
        source,
        &[("src/pkg/__init__.py", "TABLE = {\"Alias\": \"pkg.engines.cache\"}\n")],
        "`pkg.engines.cache` is no name the split can route",
    )?;
    refused(
        source,
        &[("src/pkg/__init__.py", "TABLE = {NAME: \"pkg.engines.cache\"}\n")],
        "`pkg.engines.cache` is no name the split can route",
    )?;
    refused(
        source,
        &[("src/pkg/__init__.py", "TABLE = [\"pkg.engines.cache\"]\n")],
        "`pkg.engines.cache` is no name the split can route",
    )?;
    refused(
        source,
        &[(
            "src/pkg/__init__.py",
            "TABLE = {\"CacheKey\": \"pkg.engines.cache\".upper()}\n",
        )],
        "`pkg.engines.cache` is no name the split can route",
    )
}

#[test]
fn split_a_models_module_that_exists_is_not_merged_into_and_refuses() -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    let project = world(source, &[(MODELS, "mine = 1\n")])?;
    let out = project.check(&BOTH)?;
    blocked(&out, "already there");
    assert_eq!(text(&project, MODELS)?, "mine = 1\n");
    assert_eq!(text(&project, MODULE)?, source);
    assert!(!project.path().join(ENTITY).exists());
    Ok(())
}

#[test]
fn split_an_entity_module_that_exists_refuses() -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    let project = world(source, &[(ENTITY, "mine = 1\n")])?;
    let out = project.check(&BOTH)?;
    blocked(&out, "already there");
    assert_eq!(text(&project, ENTITY)?, "mine = 1\n");
    assert!(!project.path().join(MODELS).exists());
    Ok(())
}

#[test]
fn split_a_module_of_companions_only_is_refused_for_it_would_leave_no_entity() -> Outcome {
    refused(
        "class CacheKey: ...\n\n\nclass CacheHit: ...\n",
        &[],
        "no class ends in the suffix of the kind, so no entity would stay: rename the entity first",
    )
}

#[test]
fn split_a_module_without_a_companion_gets_no_fix_and_no_fault() -> Outcome {
    let source = "class CacheEngine: ...\n";
    let project = world_of(
        LINES,
        source,
        &[("src/pkg/app.py", "from pkg.engines.cache import CacheEngine\n")],
    )?;
    let out = project.check(&BOTH)?;
    assert_eq!(out.code, 0, "{out:?}");
    assert_eq!(out.stderr, "");
    assert!(out.stdout.contains("t.lines"), "{}", out.stdout);
    untouched(
        &project,
        source,
        &[("src/pkg/app.py", "from pkg.engines.cache import CacheEngine\n")],
    )
}

#[test]
fn split_a_star_import_in_the_module_or_of_it_is_refused() -> Outcome {
    refused(
        "from x import *


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "a star import cannot be routed",
    )?;
    let importer = "from pkg.engines.cache import *\n";
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[("src/pkg/app.py", importer)],
        "src/pkg/app.py:1: a star import cannot be routed",
    )
}

#[test]
fn split_a_relative_import_of_the_module_or_inside_it_is_refused() -> Outcome {
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[("src/pkg/app.py", "from .engines import cache\n")],
        "relative import",
    )?;
    refused(
        "from . import other


class CacheKey: ...


class CacheEngine: ...
",
        &[],
        "relative import",
    )
}

#[test]
fn split_a_name_the_module_does_not_define_is_refused_where_an_importer_takes_it() -> Outcome {
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[("src/pkg/app.py", "from pkg.engines.cache import sep\n")],
        "`sep` is no name the split can route",
    )?;
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[(
            "src/pkg/app.py",
            "import pkg.engines.cache\n\nx = pkg.engines.cache.missing\n",
        )],
        "`missing` is no name the split can route",
    )
}

#[test]
fn split_the_module_taken_whole_is_refused_where_it_cannot_be_told_which_half() -> Outcome {
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[(
            "src/pkg/app.py",
            "import pkg.engines.cache as c\n\nx = c.CacheEngine()\nk = c.CacheKey()\nuse(c)\n",
        )],
        "src/pkg/app.py:5",
    )?;
    refused(
        "class CacheKey: ...\n\n\nclass CacheEngine: ...\n",
        &[(
            "tests/test_it.py",
            "def test(mocker) -> None:\n    mocker.patch(\"pkg.engines.cache\")\n",
        )],
        "is no name the split can route",
    )
}

#[test]
fn split_a_read_only_importer_is_a_fault_and_nothing_is_written() -> Outcome {
    let source = "class CacheKey: ...\n\n\nclass CacheEngine: ...\n";
    let importer = "from pkg.engines.cache import CacheKey\n";
    let project = world(source, &[("src/pkg/app.py", importer)])?;
    fs::set_permissions(project.path().join("src/pkg/app.py"), fs::Permissions::from_mode(0o444))?;
    let out = project.check(&BOTH)?;
    blocked(&out, "read-only");
    untouched(&project, source, &[("src/pkg/app.py", importer)])
}

///// the flags, the report, the second check /////

#[test]
fn split_fix_alone_leaves_the_tree_untouched() -> Outcome {
    let project = world(SOURCE, &[])?;
    let out = project.check(&["--fix"])?;
    assert_eq!(out.code, 0, "{out:?}");
    assert!(!out.stdout.contains("Fixed"), "{}", out.stdout);
    untouched(&project, SOURCE, &[])
}

#[test]
fn split_the_fix_is_in_the_report_replacements_first_then_the_creation_then_the_move() -> Outcome {
    let project = world(
        SOURCE,
        &[("src/pkg/app.py", "from pkg.engines.cache import CacheKey\n")],
    )?;
    let report = project.json(&[])?;
    let fix = &report["findings"][0]["fix"];
    assert_eq!(fix["safety"], "unsafe");
    let edits = fix["edits"].as_array().ok_or("no edits")?;
    let kinds: Vec<&str> = edits.iter().filter_map(|edit| edit["edit"].as_str()).collect();
    let last = kinds.len() - 2;
    assert_eq!(kinds[last..], ["create", "move"], "{fix}");
    assert!(kinds[..last].iter().all(|kind| *kind == "replace"), "{fix}");
    assert_eq!(edits[last]["path"], MODELS);
    assert_eq!(
        edits[last + 1],
        serde_json::json!({"edit": "move", "from": MODULE, "to": ENTITY})
    );
    Ok(())
}

#[test]
fn split_the_second_check_finds_no_companion_in_the_entity_and_none_in_models() -> Outcome {
    let project = world(
        SOURCE,
        &[("src/pkg/app.py", "from pkg.engines.cache import CacheKey\n")],
    )?;
    let first = project.check(&BOTH)?;
    assert_eq!(first.code, 0, "{first:?}");
    assert!(first.stdout.contains("Fixed 1 finding."), "{}", first.stdout);
    let again = project.json(&[])?;
    assert_eq!(again["findings"].as_array().ok_or("no findings")?.len(), 0, "{again}");
    Ok(())
}

#[test]
fn split_the_non_python_mentions_are_reported_on_the_finding() -> Outcome {
    let project = world(SOURCE, &[("tach.toml", "path = \"pkg.engines.cache\"\n")])?;
    let report = project.json(&[])?;
    let message = report["findings"][0]["message"].as_str().ok_or("no message")?;
    assert!(message.contains(": also named in tach.toml:1"), "{message}");
    Ok(())
}

#[test]
fn split_law_test_proves_the_files_a_split_makes() -> Outcome {
    let project = world(SOURCE, &[])?;
    let out = project.run(&["test"])?;
    assert_eq!(out.code, 0, "{out:?}");
    Ok(())
}

#[test]
fn split_a_rule_that_splits_needs_a_fix_policy_and_a_fix_policy_needs_the_split() -> Outcome {
    for rule in [
        RULE.replace("fix: {safety: unsafe}", "fix: {safety: none, reason: x}"),
        RULE.replace(", relocate: package", ""),
    ] {
        let project = world_of(&rule, SOURCE, &[])?;
        let out = project.check(&[])?;
        assert_eq!(out.code, 2, "{out:?}");
        assert!(out.stderr.contains("t.split"), "{}", out.stderr);
    }
    Ok(())
}

#[test]
fn split_crlf_files_are_written_with_crlf() -> Outcome {
    split(
        "from dataclasses import dataclass\r\nimport os\r\n\r\n\r\n@dataclass\r\nclass CacheKey:\r\n    name: str\r\n\r\n\r\nclass CacheEngine:\r\n    key: CacheKey\r\n    root = os.sep\r\n",
        "import os\r\n\r\nfrom pkg.engines.cache.models import CacheKey\r\n\r\n\r\nclass CacheEngine:\r\n    key: CacheKey\r\n    root = os.sep\r\n",
        "from dataclasses import dataclass\r\n\r\n\r\n@dataclass\r\nclass CacheKey:\r\n    name: str\r\n",
    )
}
