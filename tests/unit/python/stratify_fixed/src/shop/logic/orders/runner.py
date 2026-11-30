from shop.engines.cache.engine import CacheEngine
from shop.engines.cache.models import CacheKey


class OrderRunner:
    def __init__(self, cache: CacheEngine) -> None:
        self._cache = cache

    def run(self, order: str) -> bool:
        return self._cache.get(CacheKey("orders", order)) is not None
