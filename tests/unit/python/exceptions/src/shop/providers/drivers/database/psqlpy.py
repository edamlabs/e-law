from typing import cast

from shop.models import Row


class PsqlpyDriver:
    def decode(self, raw: object) -> Row:
        return cast(Row, raw)  # law: ignore[symbolon.no-cast]

    def decode_many(self, raw: object) -> list[Row]:
        return cast(list[Row], raw)

    def oldest(self, rows: list[Row]) -> Row:
        return rows.pop(0)  # law: ignore[metron.no-pop-front]
