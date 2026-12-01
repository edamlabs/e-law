from shop.providers.adapters.document.anytomd.adapter import AnytomdDocumentAdapter
from shop.providers.drivers.service.command.ground.driver import GroundCommandDriver
from shop.providers.drivers.service.command.ground.models import FeedbackWire

PROVIDERS = (GroundCommandDriver, AnytomdDocumentAdapter, FeedbackWire)
