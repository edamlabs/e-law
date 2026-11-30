from shop.ports.base.processor import Processor


class CatalogProcessor(Processor[[str], str]):
    async def run(self, text: str) -> str:
        return text


class ReaderProcessor(Processor[[str], str]):
    async def run(self, text: str) -> str:
        return text
