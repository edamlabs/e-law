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
