class SignedHTTP: ...


class HTTPDriver:
    def open(self) -> SignedHTTP:
        return SignedHTTP()
