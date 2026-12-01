from shop.providers.drivers.service.command.wires import FeedbackWire


class GroundCommandDriver:
    wire: type[FeedbackWire] = FeedbackWire
