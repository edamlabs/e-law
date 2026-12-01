from shop.ports.base.engine import Engine


class CacheEngine(Engine):
    async def run(self) -> None: ...


class LockEngine:
    async def run(self) -> None: ...
