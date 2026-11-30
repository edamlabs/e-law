"""The kinds a scan reads."""

from dataclasses import dataclass
from enum import StrEnum


##### ENUMS #####

class Mode(StrEnum):
    FAST = "fast"
    FULL = "full"


##### MODELS #####

@dataclass
class ScanResult:
    mode: Mode
