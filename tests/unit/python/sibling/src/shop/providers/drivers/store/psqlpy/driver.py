from shop.providers.drivers.store.psqlpy.models import Row


class PsqlpyDriver:
    row: type[Row] = Row
