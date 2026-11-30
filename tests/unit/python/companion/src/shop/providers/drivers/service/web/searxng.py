from shop.providers.drivers.service.web.wires import QueryWire


class SearxngWebDriver:
    query: type[QueryWire] = QueryWire
