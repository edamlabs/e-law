class RedisClient:
    def __init__(self, url: str) -> None:
        self._url = url

    async def get(self, key: str) -> bytes | None:
        return None
