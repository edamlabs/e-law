from dataclasses import dataclass
from typing import Protocol


@dataclass
class IngestRead:
    text: str


class IngestFile(Protocol):
    text: str
