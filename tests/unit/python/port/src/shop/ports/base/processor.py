from typing import Protocol


class Processor[**P, R](Protocol):
    async def run(self, *args: P.args, **kwargs: P.kwargs) -> R: ...
