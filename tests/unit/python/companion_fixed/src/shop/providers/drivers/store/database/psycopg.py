class PsycopgTransaction: ...


class PsycopgDatabaseDriver:
    def open(self) -> PsycopgTransaction:
        return PsycopgTransaction()
