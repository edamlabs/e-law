from shop.providers.adapters.document.models import Page


class AnytomdDocumentAdapter:
    page: type[Page] = Page
