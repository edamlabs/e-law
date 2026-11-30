from shop.engines.cache.models import CacheEntry, CacheHit, CacheKey, CacheMiss


class CacheEngine:
    def __init__(self) -> None:
        self._store: dict[CacheKey, CacheEntry] = {}

    def get(self, key: CacheKey) -> CacheHit | CacheMiss:
        return CacheHit(entry) if (entry := self._store.get(key)) else CacheMiss(key)
