from shop.providers.drivers.service.command.ground.wires import FeedbackWire


class GroundCommandDriver:
    wire: type[FeedbackWire] = FeedbackWire
