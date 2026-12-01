from shop.providers.adapters.document.anytomd import AnytomdDocumentAdapter
from shop.providers.drivers.service.command.ground import GroundCommandDriver
from shop.providers.drivers.service.command.models import FeedbackWire

PROVIDERS = (GroundCommandDriver, AnytomdDocumentAdapter, FeedbackWire)
