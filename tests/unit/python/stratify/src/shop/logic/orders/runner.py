from shop.engines.cache import CacheEngine, CacheKey


class OrderRunner:
    def __init__(self, cache: CacheEngine) -> None:
        self._cache = cache

    def run(self, order: str) -> bool:
        return self._cache.get(CacheKey("orders", order)) is not None
