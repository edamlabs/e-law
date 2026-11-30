import shop.engines.cache.models
from shop.engines.cache.engine import CacheEngine
from shop.engines.cache.models import CacheKey


def test_cache_miss(mocker) -> None:
    mocker.patch("shop.engines.cache.engine.CacheEngine.get")
    assert shop.engines.cache.models.CacheMiss(CacheKey("a", "b")).key.name == "b"
    assert CacheEngine() is not None
