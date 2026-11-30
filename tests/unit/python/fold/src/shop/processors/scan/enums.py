"""The kinds a scan reads."""

from enum import StrEnum


class Mode(StrEnum):
    FAST = "fast"
    FULL = "full"
