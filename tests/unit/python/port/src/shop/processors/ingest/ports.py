from dataclasses import dataclass
from typing import Protocol


class IngestFile(Protocol):
    text: str


@dataclass
class IngestRead:
    text: str
