from shop.providers.drivers.service.command.ground.models import FeedbackWire


class GroundCommandDriver:
    wire: type[FeedbackWire] = FeedbackWire
