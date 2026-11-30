from shop.providers.drivers.service.web.wires import QueryWire


class SerperWebDriver:
    query: type[QueryWire] = QueryWire
