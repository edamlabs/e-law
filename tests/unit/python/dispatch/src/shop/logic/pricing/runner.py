class PricingRunner:
    def run(self, tier: str, amount: float) -> float:
        if tier == "gold":
            rate = 0.8
        elif tier == "silver":
            rate = 0.9
        else:
            rate = 1.0
        return amount * rate

    def total(self, items: list[float]) -> float:
        total = 0.0
        for item in items:
            total += item
        return total

    def first(self, queue: list[str]) -> str:
        return queue.pop(0)

    def cheapest(self, prices: list[float]) -> float:
        return sorted(prices)[0]
