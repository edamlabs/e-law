import shop.engines.cache
from shop.engines.cache import CacheEngine, CacheKey


def test_cache_miss(mocker) -> None:
    mocker.patch("shop.engines.cache.CacheEngine.get")
    assert shop.engines.cache.CacheMiss(CacheKey("a", "b")).key.name == "b"
    assert CacheEngine() is not None
