from typing import Protocol


class Engine(Protocol):
    async def run(self) -> None: ...
