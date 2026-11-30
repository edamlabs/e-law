from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class CacheKey:
    namespace: str
    name: str


@dataclass(frozen=True, slots=True)
class CacheEntry:
    key: CacheKey
    value: bytes


@dataclass(frozen=True, slots=True)
class CacheHit:
    entry: CacheEntry


@dataclass(frozen=True, slots=True)
class CacheMiss:
    key: CacheKey


class CacheEngine:
    def __init__(self) -> None:
        self._store: dict[CacheKey, CacheEntry] = {}

    def get(self, key: CacheKey) -> CacheHit | CacheMiss:
        return CacheHit(entry) if (entry := self._store.get(key)) else CacheMiss(key)
