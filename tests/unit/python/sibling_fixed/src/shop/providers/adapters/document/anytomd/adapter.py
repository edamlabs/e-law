from shop.providers.adapters.document.anytomd.models import Page


class AnytomdDocumentAdapter:
    page: type[Page] = Page
