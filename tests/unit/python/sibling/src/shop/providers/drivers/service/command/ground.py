from shop.providers.drivers.service.command.models import FeedbackWire


class GroundCommandDriver:
    wire: type[FeedbackWire] = FeedbackWire
