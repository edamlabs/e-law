from dataclasses import dataclass

from shop.processors.scan.enums import Mode


@dataclass
class ScanResult:
    mode: Mode
