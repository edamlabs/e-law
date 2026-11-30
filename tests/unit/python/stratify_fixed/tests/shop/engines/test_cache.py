import shop.engines.cache.engine
from shop.engines.cache.engine import CacheEngine, CacheKey


def test_cache_miss(mocker) -> None:
    mocker.patch("shop.engines.cache.engine.CacheEngine.get")
    assert shop.engines.cache.engine.CacheMiss(CacheKey("a", "b")).key.name == "b"
    assert CacheEngine() is not None
